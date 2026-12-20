//! A Tokyo listing's reports brought up to date in a store from EDINET,
//! through the caller's `Http`, with the user's own API key: the device's
//! way to read EDINET directly, as `edgar::sync` is EDGAR's. EDINET lists
//! documents by day, not by company, so finding a company's reports takes
//! the day lists (`day_reports`, which the caller indexes); its reports
//! themselves are then fetched and stored (`sync_reports`) as the server
//! stores them (atecce/optimates' load-equities).
//!
//! The key goes in the URL (EDINET's API takes it nowhere else), so no URL
//! is ever put in an error or a progress line here: a date or a document's
//! id stands in.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::NaiveDate;

use super::report::{kind, read_csv};
use super::{csv_files, day_list_url, document_csv_url, DayList, Document};
use crate::item::{Filed, Source};
use crate::sources::edgar::sync::Synced;
use crate::sources::Http;
use crate::store::{FactRow, FilingRow, ListingRow, Store};
use crate::{Issuer, Ticker};

/// The server's client keeps the same pace.
const MIN_INTERVAL: Duration = Duration::from_millis(500);

/// EDINET's API, paced, with the key added to each URL and kept out of
/// every message.
pub struct Edinet {
    http: Arc<dyn Http>,
    key: String,
    last: Option<Instant>,
}

impl Edinet {
    pub fn new(http: Arc<dyn Http>, key: &str) -> Edinet {
        Edinet { http, key: key.to_string(), last: None }
    }

    /// GET `url` (which has a query already) with the key; `what` names it
    /// in errors (a date, a document's id), never the URL.
    fn get(&mut self, url: &str, what: &str) -> Result<(u16, Vec<u8>), String> {
        if let Some(t) = self.last { std::thread::sleep(MIN_INTERVAL.saturating_sub(t.elapsed())) }
        self.last = Some(Instant::now());
        let keyed = format!("{}&Subscription-Key={}", url, self.key);
        let reply = crate::sources::get_blocking(&*self.http, keyed, vec![]).map_err(|_| format!("EDINET, {}: not reached", what))?;
        Ok((reply.status, reply.body))
    }

    /// The reports filed on `date` (annual, semiannual and quarterly, with
    /// their facts as CSV, not withdrawn): Some, possibly empty; or an error
    /// in EDINET's words (a bad key: its message, not the URL).
    pub fn day_reports(&mut self, date: NaiveDate) -> Result<Vec<Document>, String> {
        let (status, body) = self.get(&day_list_url(date), &date.to_string())?;
        let v: serde_json::Value = serde_json::from_slice(&body)
            .map_err(|e| format!("EDINET, {}: HTTP {}, {}", date, status, e))?;
        // {"metadata": {"status": "200", …}, "results": […]}, or
        // {"StatusCode": 401, "message": …} for a bad key.
        let code = v.pointer("/metadata/status").and_then(|s| s.as_str()).map(str::to_string)
            .or_else(|| v.get("StatusCode").map(|s| s.to_string())).unwrap_or_default();
        match code.as_str() {
            "200" => Ok(serde_json::from_value::<DayList>(v).map_err(|e| format!("EDINET, {}: {}", date, e))?
                .results.into_iter().filter(Document::is_report).collect()),
            // Before the API's window: nothing to list.
            "404" => Ok(Vec::new()),
            _ => {
                let message = v.pointer("/metadata/message").or_else(|| v.get("message"))
                    .and_then(|m| m.as_str()).unwrap_or("");
                Err(format!("EDINET, {}: {} {}", date, code, message))
            }
        }
    }

    /// Store `ticker`'s reports among `documents` (its own, from the day
    /// lists) that `store` doesn't have yet: each one's CSV files fetched,
    /// read with the shared reader, and stored as the server stores them
    /// (the docID as accession, filed the day it was submitted). The issuer
    /// is the reports' EDINET code, named as its filer.
    pub fn sync_reports<S: Store>(&mut self, store: &mut S, ticker: &str, documents: &[Document],
                                  progress: &mut dyn FnMut(&str)) -> Result<Synced, String> {
        let err = |e: S::Error| e.to_string();
        let listed = Ticker::new(ticker);
        let Some(first) = documents.iter().find(|d| d.edinet_code.is_some()) else {
            return Err(format!("{}: no reports found on EDINET yet", ticker));
        };
        let code = first.edinet_code.clone().unwrap_or_default();
        let name = first.filer_name.clone().unwrap_or_else(|| format!("EDINET {}", code));
        let issuer = match store.issuer_by_edinet_code(&code).map_err(err)? {
            Some(i) => i,
            None => store.add_edinet_issuer(&name, &code).map_err(err)?,
        };
        store.put_listing(&ListingRow { ticker: listed.as_str().to_string(), issuer_id: issuer.id,
                                        exchange: Some("TSE".into()), currency: "JPY".into() }).map_err(err)?;
        let Some(who) = Issuer::edinet_code(&code) else { return Err(format!("{}: not an EDINET code", code)) };

        let known: HashSet<String> = store.accessions(issuer.id).map_err(err)?.into_iter().collect();
        let mut synced = Synced { issuer_id: issuer.id, name: issuer.name.clone(), ..Synced::default() };
        for d in documents.iter().filter(|d| !known.contains(&d.doc_id)) {
            // "2025-06-18 09:00", Japan time: the day the market learned of it.
            let Some(filed_at) = d.submitted.as_deref().and_then(|s| s.get(..10)).and_then(|s| s.parse().ok()) else {
                synced.failures.push(format!("{}: no submission date", d.doc_id));
                continue;
            };
            let row = FilingRow { accession: d.doc_id.clone(), issuer_id: issuer.id, source: "edinet".into(),
                                  form: d.doc_type.clone().unwrap_or_default(), period_end: d.period_end, filed_at };
            let Some(kind) = d.doc_type.as_deref().and_then(|t| kind(t, d.description.as_deref())) else {
                // Not a report this reads: stored, so not asked again.
                store.put_filing(&row).map_err(err)?;
                synced.without_statements += 1;
                continue;
            };
            let (status, body) = match self.get(&document_csv_url(&d.doc_id), &d.doc_id) {
                Ok(r) => r,
                Err(e) => { synced.failures.push(e); continue }
            };
            // A refusal is JSON, not a zip.
            if status != 200 || body.starts_with(b"{") {
                synced.failures.push(format!("EDINET, {}: HTTP {}", d.doc_id, status));
                continue;
            }
            let filed = Filed { accession: d.doc_id.clone(), filed: filed_at, source: Source::Edinet,
                                form: row.form.clone(), period_end: d.period_end };
            let items = match csv_files(&body).map_err(|e| e.to_string())
                .and_then(|files| read_csv(&filed, kind, listed, who, files).map_err(|e| e.to_string())) {
                Ok(items) => items,
                Err(e) => { synced.failures.push(format!("{}: {}", d.doc_id, e)); continue }
            };
            let facts: Vec<FactRow> = items.iter()
                .filter(|it| it.val.is_finite() && !it.derived)
                .map(|it| FactRow { issuer_id: issuer.id, item: it.item.to_string(), period: it.p.to_string(),
                                    period_end: it.date, currency: it.currency.to_string(), value: it.val,
                                    accession: d.doc_id.clone() })
                .collect();
            store.put_filing(&row).map_err(err)?;
            let new = store.put_facts(&facts).map_err(err)?;
            synced.filings += 1;
            synced.facts += new;
            progress(&format!("{} {} ({}): {} facts", listed.as_str(), d.doc_id, row.form, new));
        }
        Ok(synced)
    }
}

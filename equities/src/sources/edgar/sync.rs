//! An issuer brought up to date from EDGAR, by the caller's `Http` into the
//! caller's `Store`: what the devices do when a company isn't kept locally
//! and api.atec.pub can't be reached (LRU.md). Only filings the store hasn't
//! seen are fetched, a few requests each (the summary, then the cover and
//! statement pages), paced under the SEC's ten a second. The facts are kept
//! as read; equities' corrections and derivations apply when they're read.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::filing::{EdgarFiling, Pages};
use super::{filing_file_url, filings_of, find_cik, parse_cik, submissions_page_url, submissions_url, Company,
            Filing, FilingColumns, Submissions, TickerMap, FORMS, TICKERS_URL};
use crate::item::{Filed, Source};
use crate::sources::{Header, Http};
use crate::statements::Statements;
use crate::store::{FactRow, FilingRow, ListingRow, Store};
use crate::{Issuer, Ticker};

/// The SEC's fair access: at most ten requests a second, from a client
/// that names whom to contact.
const PACE: Duration = Duration::from_millis(110);

/// What a sync did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Synced {
    /// The issuer's id in the store.
    pub issuer_id: i32,
    pub name: String,
    /// Filings fetched and read.
    pub filings: usize,
    /// Filings EDGAR has no statement pages for (before 2009's XBRL).
    pub without_statements: usize,
    /// Facts new to the store.
    pub facts: usize,
    /// Filings that failed, with why; the rest are kept.
    pub failures: Vec<String>,
}

/// `Http`, paced, with the User-Agent the SEC asks for, returning bodies.
struct Sec {
    http: Arc<dyn Http>,
    contact: String,
    last: Mutex<Option<Instant>>,
}

impl Sec {
    fn get(&self, url: &str) -> Result<Option<String>, String> {
        {
            let mut last = self.last.lock().unwrap();
            if let Some(t) = *last {
                let since = t.elapsed();
                if since < PACE { std::thread::sleep(PACE - since) }
            }
            *last = Some(Instant::now());
        }
        let headers = vec![Header { name: "User-Agent".into(), value: self.contact.clone() }];
        let reply = crate::sources::get_blocking(&*self.http, url.to_string(), headers).map_err(|e| format!("{}: {}", url, e))?;
        match reply.status {
            200 => String::from_utf8(reply.body).map(Some).map_err(|e| format!("{}: {}", url, e)),
            404 => Ok(None),
            s => Err(format!("{}: HTTP {}", url, s)),
        }
    }
}

/// Bring `ticker`'s issuer (or `CIK…`'s) up to date in `store` from EDGAR:
/// its name and listings, and the 10-Ks, 10-Qs and 20-Fs not yet stored.
/// `contact` is the User-Agent the SEC requires ("Name email"); `progress`
/// hears a line as each filing is read.
pub fn sync_issuer<S: Store>(http: Arc<dyn Http>, store: &mut S, contact: &str, ticker: &str,
                             progress: &mut dyn FnMut(&str)) -> Result<Synced, String> {
    let sec = Arc::new(Sec { http, contact: contact.to_string(), last: Mutex::new(None) });
    let err = |e: S::Error| e.to_string();

    // The CIK: given, or the store's listing, or the SEC's ticker map.
    let cik = match parse_cik(ticker) {
        Some(c) => c,
        None => match store.listing(ticker).map_err(err)? {
            Some(l) => store.issuer(l.issuer_id).map_err(err)?.and_then(|i| i.cik).map(|c| c as u64)
                .ok_or_else(|| format!("{}: listed, but its issuer has no CIK", ticker))?,
            None => {
                let map: TickerMap = serde_json::from_str(&sec.get(TICKERS_URL)?.ok_or("no ticker map")?)
                    .map_err(|e| format!("the ticker map: {}", e))?;
                find_cik(&map, ticker).ok_or_else(|| format!("{}: not in the SEC's ticker map", ticker))?
            }
        },
    };

    // The filing list: the company, and its filings, in pages.
    let text = sec.get(&submissions_url(cik))?.ok_or_else(|| format!("CIK {}: no filing list", cik))?;
    let company: Company = serde_json::from_str(&text).map_err(|e| format!("CIK {}: {}", cik, e))?;
    let subs: Submissions = serde_json::from_str(&text).map_err(|e| format!("CIK {}: {}", cik, e))?;
    let mut pages = vec![subs.filings.recent];
    for file in &subs.filings.files {
        let page: FilingColumns = serde_json::from_str(&sec.get(&submissions_page_url(&file.name))?.unwrap_or_default())
            .map_err(|e| format!("{}: {}", file.name, e))?;
        pages.push(page);
    }
    let filings = filings_of(cik, pages, &FORMS);

    // The issuer and its listings.
    let issuer = match store.issuer_by_cik(cik as i64).map_err(err)? {
        Some(i) => i,
        None => store.add_issuer(&company.name, Some(cik as i64), company.sic.as_deref()).map_err(err)?,
    };
    for (i, t) in company.tickers.iter().enumerate() {
        let exchange = company.exchanges.get(i).cloned().flatten();
        store.put_listing(&ListingRow { ticker: t.clone(), issuer_id: issuer.id, exchange, currency: "USD".into() }).map_err(err)?;
    }

    // The filings not yet stored, oldest first.
    let known: HashSet<String> = store.accessions(issuer.id).map_err(err)?.into_iter().collect();
    let todo: Vec<&Filing> = filings.iter().filter(|f| !known.contains(&f.accession)).collect();
    let label = Ticker::new(company.tickers.first().map(String::as_str).unwrap_or(ticker));
    let mut synced = Synced { issuer_id: issuer.id, name: company.name.clone(), ..Synced::default() };
    for (n, f) in todo.iter().enumerate() {
        let filed = Filed { accession: f.accession.clone(), filed: f.filing_date, source: Source::Edgar,
                            form: f.form.clone(), period_end: Some(f.report_date) };
        let row = FilingRow { accession: f.accession.clone(), issuer_id: issuer.id, source: "edgar".into(),
                              form: f.form.clone(), period_end: Some(f.report_date), filed_at: f.filing_date };
        let summary = match sec.get(&filing_file_url(f, "FilingSummary.xml")) {
            Ok(Some(s)) if s.contains("<HtmlFileName>") => s,
            Ok(_) => {
                // Before EDGAR rendered statements: stored, so not asked again.
                store.put_filing(&row).map_err(err)?;
                synced.without_statements += 1;
                continue;
            }
            Err(e) => { synced.failures.push(e); continue }
        };
        let (pager, filing) = (sec.clone(), (*f).clone());
        let pages: Pages = Box::new(move |file| Ok(pager.get(&filing_file_url(&filing, file))?.ok_or_else(|| format!("{} missing", file))?));
        let read = EdgarFiling::new(filed, label, Issuer::Sec(cik), &summary, pages).read();
        let facts: Vec<FactRow> = read.items.iter()
            .filter(|it| it.filing.is_some() && it.val.is_finite() && !it.derived)
            .map(|it| FactRow { issuer_id: issuer.id, item: it.item.to_string(), period: it.p.to_string(),
                                period_end: it.date, currency: it.currency.to_string(), value: it.val,
                                accession: f.accession.clone() })
            .collect();
        if facts.is_empty() && !read.notes.is_empty() {
            synced.failures.push(format!("{} {}: {}", f.form, f.accession, read.notes.join("; ")));
            continue;
        }
        store.put_filing(&row).map_err(err)?;
        let new = store.put_facts(&facts).map_err(err)?;
        synced.filings += 1;
        synced.facts += new;
        progress(&format!("{} {} {} of {}: {} {} ({}), {} facts", label.as_str(), cik, n + 1, todo.len(), f.form, f.report_date, f.accession, new));
    }
    Ok(synced)
}

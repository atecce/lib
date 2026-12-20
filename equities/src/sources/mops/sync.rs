//! A Taiwan listing's reports brought up to date in a store from MOPS,
//! through the caller's `Http`: the device's way to read MOPS directly, as
//! `edgar::sync` is EDGAR's. The quarters already stored aren't asked for
//! again; a quarter long overdue with no report is stored empty, so it isn't
//! either. Filings and facts are named as the server stores them
//! (atecce/optimates' load-equities): "MOPS-2330-2025Q2", form "Q2" or
//! "annual", filed on the day it was due.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Datelike, NaiveDate};

use super::report::read_page;
use super::{code, due, id, quarter_end, report_url, has_statements, FIRST_YEAR};
use crate::item::{Filed, Source};
use crate::sources::edgar::sync::Synced;
use crate::sources::Http;
use crate::store::{FactRow, FilingRow, ListingRow, Store};
use crate::Ticker;

/// MOPS publishes no rate limit; one request every two seconds is polite
/// (the server's fetcher keeps the same).
const MIN_INTERVAL: Duration = Duration::from_secs(2);

/// A quarter with no report this long after it's due won't get one.
const OVERDUE_DAYS: i64 = 183;

/// Bring `ticker`'s reports ("2330.TW") up to date in `store` from MOPS,
/// up to `today`. `progress` hears a line as each quarter is read.
pub fn sync_listing<S: Store>(http: Arc<dyn Http>, store: &mut S, ticker: &str, today: NaiveDate,
                              progress: &mut dyn FnMut(&str)) -> Result<Synced, String> {
    let err = |e: S::Error| e.to_string();
    let code = code(ticker);
    let listed = Ticker::new(ticker);

    // The issuer (by its MOPS code) and the listing, traded in TWD.
    let issuer = match store.issuer_by_mops_code(&code).map_err(err)? {
        Some(i) => i,
        None => store.add_mops_issuer(&format!("MOPS {}", code), &code).map_err(err)?,
    };
    store.put_listing(&ListingRow { ticker: listed.as_str().to_string(), issuer_id: issuer.id,
                                    exchange: Some("TWSE".into()), currency: "TWD".into() }).map_err(err)?;

    let known: HashSet<String> = store.accessions(issuer.id).map_err(err)?.into_iter().collect();
    let mut synced = Synced { issuer_id: issuer.id, name: issuer.name.clone(), ..Synced::default() };
    let mut last: Option<Instant> = None;
    let mut get = |url: &str| {
        if let Some(t) = last { std::thread::sleep(MIN_INTERVAL.saturating_sub(t.elapsed())) }
        last = Some(Instant::now());
        crate::sources::get_blocking(&*http, url.to_string(), vec![]).map_err(|e| format!("{}: {}", url, e))
    };
    for year in FIRST_YEAR..=today.year() {
        for quarter in 1..=4 {
            let accession = id(&code, year, quarter);
            // Stored already, or not due yet.
            if known.contains(&accession) || due(year, quarter) > today { continue }
            let form = if quarter == 4 { "annual".to_string() } else { format!("Q{}", quarter) };
            let row = FilingRow { accession: accession.clone(), issuer_id: issuer.id, source: "mops".into(),
                                  form: form.clone(), period_end: Some(quarter_end(year, quarter)), filed_at: due(year, quarter) };
            // Consolidated statements, or the company's own where it has none.
            let mut page = None;
            for report in ["C", "A"] {
                match get(&report_url(&code, year, quarter, report)) {
                    Ok(reply) if reply.status == 200 && has_statements(&reply.body) => { page = Some(reply.body); break }
                    Ok(_) => {}
                    Err(e) => { synced.failures.push(e); break }
                }
            }
            let Some(page) = page else {
                // Long overdue with no report: stored empty, not asked again.
                if (today - due(year, quarter)).num_days() > OVERDUE_DAYS {
                    store.put_filing(&row).map_err(err)?;
                    synced.without_statements += 1;
                }
                continue;
            };
            let filed = Filed { accession: accession.clone(), filed: due(year, quarter), source: Source::Mops,
                                form, period_end: Some(quarter_end(year, quarter)) };
            let items = read_page(&filed, listed, std::io::Cursor::new(page)).map_err(|e| e.to_string())?;
            let facts: Vec<FactRow> = items.iter()
                .filter(|it| it.val.is_finite() && !it.derived)
                .map(|it| FactRow { issuer_id: issuer.id, item: it.item.to_string(), period: it.p.to_string(),
                                    period_end: it.date, currency: it.currency.to_string(), value: it.val,
                                    accession: accession.clone() })
                .collect();
            store.put_filing(&row).map_err(err)?;
            let new = store.put_facts(&facts).map_err(err)?;
            synced.filings += 1;
            synced.facts += new;
            progress(&format!("{} {}: {} facts", listed.as_str(), accession, new));
        }
    }
    Ok(synced)
}

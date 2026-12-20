//! The SEC filer (CIK) of each company that left the S&P 500 since a date
//! and isn't a member today, matched by name and by when it was still
//! filing (equities::names); first checked against today's members, whose
//! CIKs Wikipedia gives.
//!
//!     sp500_ciks FILERS.tsv [YYYY-MM-DD] > matches.tsv
//!
//! FILERS.tsv is the edgar crate's `universe --operating`: CIK, name,
//! tickers, SIC, first and last report, former names, tab-separated. Prints, for each
//! company gone: removal date, ticker, name, how found, CIK (or nothing).

use std::collections::BTreeSet;

use chrono::NaiveDate;
use equities::names::{find, Filer, Found};
use equities::sources::sp500::History;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).ok_or("usage: sp500_ciks FILERS.tsv [YYYY-MM-DD]")?;
    let since: NaiveDate = args.get(2).map(|d| d.parse()).transpose()?.unwrap_or(NaiveDate::from_ymd_opt(2011, 1, 3).unwrap());
    let filers: Vec<Filer> = std::fs::read_to_string(path)?.lines().filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        Some(Filer {
            cik: f.first()?.trim_start_matches("CIK").parse().ok()?,
            name: f.get(1)?.to_string(),
            first: f.get(4)?.parse().ok()?,
            last: f.get(5)?.parse().ok()?,
            tickers: f.get(2).map(|t| t.split(',').filter(|t| !t.is_empty()).map(String::from).collect()).unwrap_or_default(),
            former: f.get(6).map(|n| n.split(" | ").filter(|n| !n.is_empty()).map(String::from).collect()).unwrap_or_default(),
        })
    }).collect();
    let h = History::parse(include_str!("../testdata/sp500-list.wiki"), include_str!("../testdata/sp500-changes.wiki"))?;

    // How good is a match by name? Today's members, whose CIKs we know.
    let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let (mut right, mut wrong, mut none) = (0, 0, 0);
    for c in h.constituents.iter().filter(|c| c.cik.is_some()) {
        match find(&c.name, &c.ticker, today, &filers, 400).cik() {
            Some(cik) if Some(cik) == c.cik => right += 1,
            Some(cik) => { wrong += 1; eprintln!("  wrong: {} {} is CIK {:?}, matched {}", c.ticker, c.name, c.cik, cik) }
            None => none += 1,
        }
    }
    eprintln!("today's members by name: {} right, {} wrong, {} not found", right, wrong, none);

    let members: BTreeSet<&str> = h.constituents.iter().map(|c| c.ticker.as_str()).collect();
    let (mut found, mut total) = ([0usize; 4], 0);
    for (date, m) in h.removed_since(since).into_iter().filter(|(_, m)| !members.contains(m.ticker.as_str())) {
        total += 1;
        let f = find(&m.name, &m.ticker, date, &filers, 400);
        let (how, i) = match f { Found::One(_) => ("one", 0), Found::Nearest(_) => ("nearest", 1), Found::Prefix(_) => ("prefix", 2), Found::None => ("none", 3) };
        found[i] += 1;
        println!("{}\t{}\t{}\t{}\t{}", date, m.ticker, m.name, how, f.cik().map(|c| c.to_string()).unwrap_or_default());
    }
    eprintln!("{} gone since {}: {} one, {} nearest of several, {} by prefix, {} not found", total, since, found[0], found[1], found[2], found[3]);
    Ok(())
}

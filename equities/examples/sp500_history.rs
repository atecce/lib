//! The S&P 500 on a day, from Wikipedia's two tables (saved wikitext, or
//! testdata's copies): its members, the steps back that didn't fit, and
//! everyone removed since.
//!
//!     sp500_history [YYYY-MM-DD] [LIST.wiki CHANGES.wiki]

use equities::sources::sp500::History;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let date = args.get(1).map(|d| d.parse()).transpose()?.unwrap_or(chrono::NaiveDate::from_ymd_opt(2011, 1, 3).unwrap());
    let (list, changes) = match (args.get(2), args.get(3)) {
        (Some(l), Some(c)) => (std::fs::read_to_string(l)?, std::fs::read_to_string(c)?),
        _ => (include_str!("../testdata/sp500-list.wiki").to_string(), include_str!("../testdata/sp500-changes.wiki").to_string()),
    };
    let h = History::parse(&list, &changes)?;
    let m = h.at(date);
    let removed = h.removed_since(date);
    println!("{}: {} members; {} today; {} removed since; {} steps that didn't fit", date, m.members.len(), h.constituents.len(), removed.len(), m.misfits.len());
    for f in &m.misfits { println!("  misfit {}", f) }
    let today: std::collections::BTreeSet<&str> = h.constituents.iter().map(|c| c.ticker.as_str()).collect();
    let gone: Vec<_> = removed.iter().filter(|(_, r)| !today.contains(r.ticker.as_str())).collect();
    println!("{} removed since and not members today:", gone.len());
    for (d, r) in gone { println!("  {} {:6} {}", d, r.ticker, r.name) }
    Ok(())
}

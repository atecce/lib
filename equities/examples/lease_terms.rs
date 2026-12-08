//! The short-lease premium in saved property pages: by term, and by the
//! month the lease would end.
//!
//!     cargo run -p equities --example lease_terms -- PAGE.html ...

use std::collections::BTreeMap;

use equities::leases::{avb_property, avb_unit, eqr_page, eqr_property, median, premiums, season, udr_page, Premium};

fn main() {
    let mut by_term: BTreeMap<u32, Vec<f64>> = BTreeMap::new();
    let mut by_end: BTreeMap<u32, Vec<f64>> = BTreeMap::new();
    let mut all: Vec<Premium> = Vec::new();
    for path in std::env::args().skip(1) {
        let html = std::fs::read_to_string(&path).unwrap_or_default();
        // Equity Residential's property pages, else AvalonBay's unit pages.
        let (p, q) = if html.contains("ea5.unitAvailability") { (eqr_property(&html), eqr_page(&html)) }
            else if html.contains("jsonObjPropertyViewModel") { (None, udr_page(&html)) }
            else { (avb_property(&html), avb_unit(&html)) };
        let terms: std::collections::BTreeSet<u32> = q.iter().map(|q| q.months).collect();
        println!("{} ({}, {}): {} quotes, terms {:?}", p.as_ref().map(|p| p.name.as_str()).unwrap_or(&path),
                 p.as_ref().map(|p| p.city.as_str()).unwrap_or(""), p.as_ref().map(|p| p.state.as_str()).unwrap_or(""), q.len(), terms);
        for x in premiums(&q) {
            all.push(x.clone());
            by_term.entry(x.months).or_default().push(x.premium);
            by_end.entry(x.ends_in).or_default().push(x.premium);
        }
    }
    println!("\nmedian premium over 12 months, by term:");
    for (m, xs) in by_term { println!("  {:>2} months: {:+5.1}% ({} quotes)", m, 100.0 * median(xs.clone()).unwrap(), xs.len()) }
    println!("by the month the lease would end:");
    for (m, xs) in by_end { println!("  {:>2}: {:+5.1}% ({} quotes)", m, 100.0 * median(xs.clone()).unwrap(), xs.len()) }
    if let Some(s) = season(&all) {
        println!("\nfitted on {} quotes moving in over {} months: term, in a month of average season", s.quotes, s.move_in_months);
        for (t, v) in &s.terms { println!("  {:>2} months: {:+5.1}%", t, 100.0 * v) }
        println!("ending in each month, over the average month:");
        for (m, v) in &s.months { println!("  {:>2}: {:+5.1}%", m, 100.0 * v) }
    }
}

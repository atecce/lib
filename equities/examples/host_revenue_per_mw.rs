//! Revenue a megawatt of capacity operating, for the companies whose power
//! characteristics::power_known_at knows: the capacity's date, its MW, and
//! the twelve months' revenue to that date from the company's EDGAR company
//! facts (the cache's companyfacts.json): a fiscal year ending there, else
//! the last fiscal year plus this year to date less last year's.
//!
//!     cargo run -p equities --example host_revenue_per_mw -- DLR=1297996 IREN=1878848 ...
use chrono::NaiveDate;

/// Each revenue element's duration facts (a company tags its total under one
/// of them, segments or a period's change under another; the largest
/// twelve months' figure among them is the total).
fn facts(cik: &str) -> Vec<Vec<(NaiveDate, NaiveDate, f64)>> {
    let cache = std::env::var("EDGAR_CACHE").unwrap_or_else(|_| format!("{}/optimates/data/edgar/cache", std::env::var("HOME").unwrap()));
    let Ok(text) = std::fs::read_to_string(format!("{cache}/{cik}/companyfacts.json")) else { return Vec::new() };
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let date = |s: &serde_json::Value| NaiveDate::parse_from_str(s.as_str()?, "%Y-%m-%d").ok();
    ["Revenues", "RevenueFromContractWithCustomerExcludingAssessedTax", "RevenueFromContractWithCustomerIncludingAssessedTax"].iter().filter_map(|element| {
        let units = v["facts"]["us-gaap"][element]["units"]["USD"].as_array()?;
        Some(units.iter().filter_map(|u| Some((date(&u["start"])?, date(&u["end"])?, u["val"].as_f64()?))).collect())
    }).collect()
}

/// The twelve months' revenue to about `end`.
fn ttm(f: &[(NaiveDate, NaiveDate, f64)], end: NaiveDate) -> Option<f64> {
    let days = |a: NaiveDate, b: NaiveDate| (b - a).num_days();
    let near = |x: NaiveDate, y: NaiveDate| (x - y).num_days().abs() <= 10;
    if let Some(y) = f.iter().find(|x| near(x.1, end) && (350..=380).contains(&days(x.0, x.1))) { return Some(y.2) }
    let ytd = f.iter().filter(|x| near(x.1, end) && days(x.0, x.1) < 350).max_by_key(|x| days(x.0, x.1))?;
    let last_end = end - chrono::Duration::days(365);
    let ytd_prev = f.iter().find(|x| near(x.1, last_end) && (days(x.0, x.1) - days(ytd.0, ytd.1)).abs() <= 10)?;
    let fy = f.iter().find(|x| near(x.1, ytd.0 - chrono::Duration::days(1)) && (350..=380).contains(&days(x.0, x.1)))?;
    Some(fy.2 + ytd.2 - ytd_prev.2)
}

fn main() {
    let date = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    println!("{:<6} {:>10} {:>8} {:>14} {:>12}", "ticker", "as of", "MW", "TTM revenue", "$m a MW");
    for arg in std::env::args().skip(1) {
        let (t, cik) = arg.split_once('=').unwrap_or((&arg, ""));
        let p = equities::characteristics::power_known_at(t, date);
        let Some((on, mw)) = p.capacity else { println!("{t:<6} no capacity known"); continue };
        // companies::revenue first (statements, the company's corrections:
        // Digital Realty's 2026 quarters, CleanSpark's fiscal 2026), four
        // quarters to the capacity's day or the fiscal year ending there;
        // else the facts' year to date.
        let rows = equities::companies::revenue(t);
        let q: Vec<f64> = rows.iter().filter(|r| r.1 == equities::Period::ThreeMonths
                && r.0 > on - chrono::Duration::days(320) && r.0 <= on + chrono::Duration::days(10)).map(|r| r.2).collect();
        let fy = rows.iter().filter(|r| r.1 == equities::Period::TwelveMonths && (r.0 - on).num_days().abs() <= 45).map(|r| r.2).next();
        let rev = (q.len() == 4).then(|| q.iter().sum()).or(fy)
            .or_else(|| facts(cik).iter().filter_map(|f| ttm(f, on)).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x)))));
        println!("{t:<6} {on} {mw:>8.0} {:>14} {:>12}", rev.map(|r| format!("{:.0}m", r / 1e6)).unwrap_or("—".into()),
                 rev.map(|r| format!("{:.2}", r / 1e6 / mw)).unwrap_or("—".into()));
    }
}

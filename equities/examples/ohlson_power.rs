//! Does revenue per megawatt predict what Ohlson's model doesn't? A pilot.
//!
//! Ohlson (1995): abnormal earnings x(t) = NI(t) - r B(t-1) follow
//! x(t+1) = ω x(t) + ν(t) + ε, ν the other information, what this year's
//! abnormal earnings don't foretell. With r held constant, that's the same
//! as asking whether a characteristic predicts next year's return on
//! (opening) equity beyond this year's:
//!
//!     ROE(t+1) = a + ω ROE(t) + γ log(revenue per MW drawn)(t) + e
//!
//! Each company-year with a year of power drawn (sources::sustainability),
//! its revenue, net income and equity from EDGAR's company-concept API
//! (perl/fetch_concept.pl's cache: NetIncomeLoss, StockholdersEquity,
//! Revenues or RevenueFromContractWithCustomerExcludingAssessedTax). Revenue
//! over the same twelve months as the power. Years with book equity at or
//! below zero dropped (ROE means nothing there). The sample is small: a
//! pilot, not a finding.
//!
//!     cargo run -p equities --example ohlson_power [--without AAPL,...]

use chrono::NaiveDate;
use serde_json::Value;

fn cache() -> String { std::env::var("EDGAR_CACHE").unwrap_or_else(|_| format!("{}/optimates/data/edgar/cache", std::env::var("HOME").unwrap())) }

/// A concept's USD facts: (start, end, value, filed).
fn facts(cik: u64, element: &str) -> Vec<(Option<NaiveDate>, NaiveDate, f64, NaiveDate)> {
    let path = format!("{}/{cik}/concept-{element}.json", cache());
    let Ok(text) = std::fs::read_to_string(&path) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<Value>(&text) else { return Vec::new() };
    let day = |x: &Value| x.as_str().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
    v["units"]["USD"].as_array().into_iter().flatten().filter_map(|f| {
        Some((day(&f["start"]), day(&f["end"])?, f["val"].as_f64()?, day(&f["filed"])?))
    }).collect()
}

/// A year's flow ending about `end` (350 to 380 days long, within six weeks
/// of it), as first filed.
fn year_flow(f: &[(Option<NaiveDate>, NaiveDate, f64, NaiveDate)], end: NaiveDate) -> Option<f64> {
    f.iter().filter(|x| x.0.is_some_and(|s| (350..=380).contains(&(x.1 - s).num_days())) && (x.1 - end).num_days().abs() <= 45)
        .min_by_key(|x| ((x.1 - end).num_days().abs(), x.3)).map(|x| x.2)
}

/// A level at about `end` (within six weeks), as first filed.
fn level(f: &[(Option<NaiveDate>, NaiveDate, f64, NaiveDate)], end: NaiveDate) -> Option<f64> {
    f.iter().filter(|x| x.0.is_none() && (x.1 - end).num_days().abs() <= 45)
        .min_by_key(|x| ((x.1 - end).num_days().abs(), x.3)).map(|x| x.2)
}

fn main() {
    let without: Vec<String> = std::env::args().skip_while(|a| a != "--without").nth(1)
        .map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    // --snapshot: each company's latest year of power whose next year's
    // outcome is still to come (ends after the registration), under the
    // registration's rules (equities::forecasts): what it records.
    let snapshot = std::env::args().any(|a| a == "--snapshot");
    let registered = equities::forecasts::REVENUE_PER_MW.registered;
    let companies: &[(&str, u64)] = &[("GOOGL", 1652044), ("MSFT", 789019), ("ORCL", 1341439), ("AAPL", 320193), ("META", 1326801),
                                      ("MU", 723125), ("TXN", 97476), ("EQIX", 1101239), ("DLR", 1297996), ("GFS", 1709048)];
    let year = chrono::Duration::days(365);
    let (mut rows, mut y) = (Vec::new(), Vec::new());
    println!("ticker year-to      $m/MW   ROE(t)  ROE(t+1)");
    for &(ticker, cik) in companies.iter().filter(|c| !without.iter().any(|w| w == c.0)) {
        let ni = facts(cik, "NetIncomeLoss");
        let eq = facts(cik, "StockholdersEquity");
        let mut rev = facts(cik, "RevenueFromContractWithCustomerExcludingAssessedTax");
        rev.extend(facts(cik, "Revenues"));
        // A year of draw a company states: its data centers' where apart.
        let readings = equities::sources::sustainability::of(ticker);
        let scope = if readings.iter().any(|r| r.scope == "data centers") { "data centers" } else { readings.first().map_or("", |r| r.scope) };
        for r in readings.iter().filter(|r| r.scope == scope) {
            let hours = ((r.to - r.from).num_days() + 1) as f64 * 24.0;
            let mw = r.mwh / hours;
            if snapshot {
                let outcome_end = r.to + year;
                if outcome_end <= registered || !equities::forecasts::SCOPES.contains(&r.scope) { continue }
                let (Some(revenue), Some(ni_t), Some(b_open)) = (year_flow(&rev, r.to), year_flow(&ni, r.to), level(&eq, r.to - year)) else {
                    println!("// {ticker} {}: not all its figures filed", r.to); continue };
                let roe = ni_t / b_open;
                if b_open <= 0.0 || roe.abs() > 1.0 { println!("// {ticker} {}: outside the rules (ROE {:.0}%)", r.to, roe * 100.0); continue }
                let (y1, m1, d1) = (chrono::Datelike::year(&r.to), chrono::Datelike::month(&r.to), chrono::Datelike::day(&r.to));
                println!("    Recorded {{ ticker: \"{ticker}\", power_year_end: d({y1}, {m1}, {d1}), roe: {roe:.4}, revenue_per_mw: {:.0}.0, scope: \"{}\" }},", revenue / mw, r.scope);
                continue;
            }
            let (Some(revenue), Some(ni_t), Some(ni_next), Some(b_open), Some(b_end)) =
                (year_flow(&rev, r.to), year_flow(&ni, r.to), year_flow(&ni, r.to + year), level(&eq, r.to - year), level(&eq, r.to)) else { continue };
            if b_open <= 0.0 || b_end <= 0.0 { continue }
            let (roe, roe_next, per_mw) = (ni_t / b_open, ni_next / b_end, revenue / mw);
            println!("{ticker:<6} {}  {:>8.1}  {:>6.1}%  {:>6.1}%", r.to, per_mw / 1e6, roe * 100.0, roe_next * 100.0);
            rows.push((roe, per_mw.ln()));
            y.push(roe_next);
        }
    }
    let n = y.len();
    println!("\n{n} company-years");
    let mean = y.iter().sum::<f64>() / n as f64;
    let r2 = |fit: &stats::regression::Fit, x: &[Vec<f64>]| {
        let ss_res: f64 = x.iter().zip(&y).map(|(xi, yi)| { let p: f64 = xi.iter().zip(&fit.coefficients).map(|(a, b)| a * b).sum(); (yi - p).powi(2) }).sum();
        let ss_tot: f64 = y.iter().map(|yi| (yi - mean).powi(2)).sum();
        1.0 - ss_res / ss_tot
    };
    let base: Vec<Vec<f64>> = rows.iter().map(|r| vec![1.0, r.0]).collect();
    let full: Vec<Vec<f64>> = rows.iter().map(|r| vec![1.0, r.0, r.1]).collect();
    if let Some(f) = stats::regression::least_squares(&base, &y, 0.0) {
        println!("ROE(t+1) = {:.3} + {:.3} ROE(t)                      t: {:.2} {:.2}   R² {:.3}", f.coefficients[0], f.coefficients[1], f.t_stats[0], f.t_stats[1], r2(&f, &base));
    }
    if let Some(f) = stats::regression::least_squares(&full, &y, 0.0) {
        println!("ROE(t+1) = {:.3} + {:.3} ROE(t) + {:.3} log($/MW)   t: {:.2} {:.2} {:.2}   R² {:.3}",
                 f.coefficients[0], f.coefficients[1], f.coefficients[2], f.t_stats[0], f.t_stats[1], f.t_stats[2], r2(&f, &full));
    }
}

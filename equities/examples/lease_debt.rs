//! Every lessee's leases read as a bond, from EDGAR's frames (one XBRL
//! concept for every company at one date): the maturity table and the
//! liability give the yield the lease debt carries and its duration; the
//! reported discount rate against Treasuries of the same duration is the
//! spread the company borrows its space at.
//!
//!     cargo run -p equities --example lease_debt -- FRAMES_DIR "1:3.48,2:3.47,..." [CIK ...]
//!
//! FRAMES_DIR holds <Concept>.CY2025Q4I.json for OperatingLeaseLiability,
//! LesseeOperatingLeaseLiabilityPaymentsDue{NextTwelveMonths,YearTwo,…,
//! AfterYearFive} and OperatingLeaseWeightedAverageDiscountRatePercent.

use std::collections::BTreeMap;

use equities::leases::{median, rate_at, LeaseDebt};
use serde_json::Value;

fn frame(dir: &str, concept: &str) -> BTreeMap<u64, (String, f64)> {
    let path = format!("{}/{}.CY2025Q4I.json", dir, concept);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default()).unwrap_or(Value::Null);
    v["data"].as_array().into_iter().flatten().filter_map(|d| {
        Some((d["cik"].as_u64()?, (d["entityName"].as_str()?.to_string(), d["val"].as_f64()?)))
    }).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = &args[0];
    let curve: Vec<(f64, f64)> = args[1].split(',').filter_map(|p| {
        let (y, r) = p.split_once(':')?;
        Some((y.parse().ok()?, r.parse::<f64>().ok()? / 100.0))
    }).collect();
    let wanted: Vec<u64> = args[2..].iter().filter_map(|c| c.parse().ok()).collect();
    let liability = frame(dir, "OperatingLeaseLiability");
    let years = ["NextTwelveMonths", "YearTwo", "YearThree", "YearFour", "YearFive"]
        .map(|y| frame(dir, &format!("LesseeOperatingLeaseLiabilityPaymentsDue{}", y)));
    let after = frame(dir, "LesseeOperatingLeaseLiabilityPaymentsDueAfterYearFive");
    let rate = frame(dir, "OperatingLeaseWeightedAverageDiscountRatePercent");
    // The undiscounted total: the table must add up to it (else its rows
    // came from different filings, as for fiscal years not ending in
    // December), and it at least the liability.
    let total = frame(dir, "LesseeOperatingLeaseLiabilityPaymentsDue");

    // name, liability, implied yield, reported rate, duration, spread
    let mut rows: Vec<(u64, String, f64, f64, Option<f64>, f64, Option<f64>)> = Vec::new();
    for (cik, (name, pv)) in &liability {
        if *pv < 1e6 { continue }
        let due: Vec<f64> = years.iter().map(|y| y.get(cik).map(|x| x.1).unwrap_or(0.0)).collect();
        if due[0] <= 0.0 { continue }
        let debt = LeaseDebt { due: [due[0], due[1], due[2], due[3], due[4]], after_five: after.get(cik).map(|x| x.1).unwrap_or(0.0), liability: *pv };
        let Some(t) = total.get(cik).map(|x| x.1) else { continue };
        let sum = due.iter().sum::<f64>() + debt.after_five;
        if (sum - t).abs() > 0.02 * t || t < *pv { continue }
        let Some(y) = debt.implied_yield() else { continue };
        let duration = debt.duration(y);
        let reported = rate.get(cik).map(|x| x.1);
        let spread = reported.and_then(|r| Some(r - rate_at(&curve, duration)?));
        rows.push((*cik, name.clone(), *pv, y, reported, duration, spread));
    }
    let total: f64 = rows.iter().map(|r| r.2).sum();
    println!("{} lessees, ${:.0}bn of operating lease debt at the end of 2025", rows.len(), total / 1e9);
    let med = |f: &dyn Fn(&(u64, String, f64, f64, Option<f64>, f64, Option<f64>)) -> Option<f64>| median(rows.iter().filter_map(f).collect()).unwrap_or(f64::NAN);
    println!("median: implied yield {:.2}%, reported rate {:.2}%, duration {:.1} years, spread over Treasuries {:+.2} points",
             100.0 * med(&|r| Some(r.3)), 100.0 * med(&|r| r.4), med(&|r| Some(r.5)), 100.0 * med(&|r| r.6));
    // By duration: a curve of lease debt, like a credit curve.
    println!("\nby duration (years): median reported rate, spread, lessees");
    for (lo, hi) in [(0.0, 2.0), (2.0, 3.0), (3.0, 4.0), (4.0, 5.0), (5.0, 7.0), (7.0, 10.0), (10.0, 99.0)] {
        let b: Vec<_> = rows.iter().filter(|r| r.5 >= lo && r.5 < hi).collect();
        let rate = median(b.iter().filter_map(|r| r.4).collect());
        let spread = median(b.iter().filter_map(|r| r.6).collect());
        let tsy = rate_at(&curve, (lo + hi.min(15.0)) / 2.0).unwrap_or(0.0);
        if let (Some(rate), Some(spread)) = (rate, spread) {
            println!("  {:>4.0}–{:<4.0} {:5.2}%  {:+5.2}  (Treasury ~{:.2}%)  {}", lo, hi, 100.0 * rate, 100.0 * spread, 100.0 * tsy, b.len());
        }
    }
    println!("\nthe largest:");
    rows.sort_by(|a, b| b.2.total_cmp(&a.2));
    for r in rows.iter().take(15) {
        println!("  {:<40} ${:>6.1}bn  yield {:5.2}%  reported {}  duration {:4.1}y  spread {}", r.1.chars().take(40).collect::<String>(), r.2 / 1e9,
                 100.0 * r.3, r.4.map(|x| format!("{:5.2}%", 100.0 * x)).unwrap_or("  –  ".into()), r.5, r.6.map(|x| format!("{:+.2}", 100.0 * x)).unwrap_or("–".into()));
    }
    if !wanted.is_empty() {
        println!("\nasked for:");
        for r in rows.iter().filter(|r| wanted.contains(&r.0)) {
            println!("  {:<40} ${:>6.2}bn  yield {:5.2}%  reported {}  duration {:4.1}y  spread {}", r.1.chars().take(40).collect::<String>(), r.2 / 1e9,
                     100.0 * r.3, r.4.map(|x| format!("{:5.2}%", 100.0 * x)).unwrap_or("  –  ".into()), r.5, r.6.map(|x| format!("{:+.2}", 100.0 * x)).unwrap_or("–".into()));
        }
    }
}

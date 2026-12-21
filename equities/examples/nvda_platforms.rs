//! NVIDIA's market value between two fiscal year ends, decomposed (FACTORS.md
//! §9's method): log market value = log revenue + log net margin + log P/E,
//! the revenue term split by each market platform's share of the revenue
//! added (data center, gaming, professional visualization, automotive, OEM
//! and other). Revenue, net income and the platforms from lib's typed
//! statements; market value the close as traded on each year end's last
//! trading day times the shares outstanding its 10-K's cover gives.
//!
//!     EQUITIES_PRICES=<closes> cargo run -p equities --example nvda_platforms -- FROM TO SHARES-FROM SHARES-TO
//!
//! FROM, TO: fiscal year ends ("2016-01-31"). Research, not a signal.

use chrono::NaiveDate;
use equities::companies::nvda;
use equities::IncomeStatement as _;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let day = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").expect("YYYY-MM-DD");
    let (from, to) = (day(&a[0]), day(&a[1]));
    let (shares_from, shares_to): (f64, f64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let year = |d: NaiveDate| nvda::filed::income_statements().iter().find(|s| s.date == d && s.p == equities::Period::TwelveMonths).expect("a 10-K's year");
    let (i0, i1) = (year(from), year(to));
    let traded = equities::prices::traded("NVDA").expect("NVIDIA's closes compiled as traded");
    let close = |d: NaiveDate| traded.iter().rev().find(|r| equities::prices::date(r.day) <= d).map(|r| r.close).unwrap();
    let mv = |d: NaiveDate, shares: f64| close(d) * shares;
    let (m0, m1) = (mv(from, shares_from), mv(to, shares_to));
    let (r0, r1) = (i0.revenue, i1.revenue);
    let (n0, n1) = (i0.net_income(), i1.net_income());
    println!("NVIDIA, fiscal {} to {}:", from.format("%Y-%m-%d"), to.format("%Y-%m-%d"));
    println!("  market value  ${:>8.1}B → ${:>8.1}B   ln {:+.2}", m0 / 1e9, m1 / 1e9, (m1 / m0).ln());
    println!("  revenue       ${:>8.1}B → ${:>8.1}B   ln {:+.2}", r0 / 1e9, r1 / 1e9, (r1 / r0).ln());
    println!("  net margin    {:>8.1}%  → {:>8.1}%    ln {:+.2}", 100.0 * n0 / r0, 100.0 * n1 / r1, ((n1 / r1) / (n0 / r0)).ln());
    println!("  P/E           {:>8.1}   → {:>8.1}     ln {:+.2}", m0 / n0, m1 / n1, ((m1 / n1) / (m0 / n0)).ln());
    let p = |d: NaiveDate| nvda::filed_breakdowns::revenue_by_market_platform().iter().find(|b| b.date == d && b.p == equities::Period::TwelveMonths).expect("its platforms that year");
    let (b0, b1) = (p(from), p(to));
    let lines: [(&str, Option<f64>, Option<f64>); 5] = [
        ("Data Center", b0.data_center, b1.data_center),
        ("Gaming", b0.gaming, b1.gaming),
        ("Professional Visualization", b0.professional_visualization, b1.professional_visualization),
        ("Automotive", b0.automotive, b1.automotive),
        ("OEM and Other", b0.oem_and_other, b1.oem_and_other),
    ];
    let added = r1 - r0;
    let term = (r1 / r0).ln();
    println!("\n  the revenue term by platform (its share of the ${:.1}B added):", added / 1e9);
    for (name, x0, x1) in lines {
        let (x0, x1) = (x0.unwrap_or(0.0), x1.unwrap_or(0.0));
        let share = (x1 - x0) / added;
        println!("  {:<28} ${:>7.1}B → ${:>7.1}B   {:>5.1}%   {:+.2}", name, x0 / 1e9, x1 / 1e9, 100.0 * share, term * share);
    }
}

//! Every company lib knows (sources::universe), ranked by what it owes
//! against what it takes in: debt principal due within its next fiscal
//! year (the latest complete debt ladder, sources::maturities) over its
//! latest fiscal year's revenue, and that year's gross interest expense
//! over the same revenue. The top 25 of each.
//!
//! Figures are paired only where they belong together: interest of the
//! revenue's own fiscal year, a ladder dated within about a year of it,
//! and a revenue year ending within two years of today (a company that
//! stopped tagging is left out, not ranked on old figures). Banks and
//! brokers (JPM, GS, SMFG, HOOD, BRK-B) are left out: their interest is
//! the cost of their funding, not a burden on revenue.
use chrono::NaiveDate;
use equities::sources::{interest, maturities, revenue, universe::universe};

const FINANCIALS: &[&str] = &["JPM", "GS", "SMFG", "HOOD", "BRK-B"];

struct Row { ticker: &'static str, end: NaiveDate, revenue: f64, interest: Option<f64>, due: Option<(NaiveDate, f64)> }

fn main() {
    let today = chrono::Local::now().date_naive();
    let near = |a: NaiveDate, b: NaiveDate, days: i64| (a - b).num_days().abs() <= days;
    let (mut rows, mut stale, mut none) = (Vec::new(), Vec::new(), Vec::new());
    for (t, _) in universe() {
        if FINANCIALS.contains(&t) { continue }
        let Some(rev) = revenue::by(t).into_iter().filter(|r| r.months == 12 && r.usd > 0.0).max_by_key(|r| r.end) else { none.push(t); continue };
        if (today - rev.end).num_days() > 730 { stale.push(t); continue }
        let interest = interest::by(t).into_iter().find(|r| r.months == 12 && near(r.end, rev.end, 45)).map(|r| r.usd);
        let due = maturities::latest(t, "debt").filter(|d| near(d.ladder.date, rev.end, 400))
            .map(|d| (d.ladder.date, maturities::due_within(&d, 1)));
        rows.push(Row { ticker: t, end: rev.end, revenue: rev.usd, interest, due });
    }
    let bn = |x: f64| format!("{:.1}", x / 1e9);
    let rank = |title: &str, key: &dyn Fn(&Row) -> Option<f64>| {
        let mut v: Vec<(f64, &Row)> = rows.iter().filter_map(|r| Some((key(r)?, r))).filter(|(k, _)| k.is_finite() && *k > 0.0).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("\n{title}\n{:<6} {:>8} {:>9} {:>9} {:>9}  {:<10}  {}", "", "ratio", "revenue", "interest", "due 1y", "year to", "ladder");
        for (k, r) in v.into_iter().take(25) {
            println!("{:<6} {:>7.1}% {:>9} {:>9} {:>9}  {:<10}  {}", r.ticker, 100.0 * k, bn(r.revenue), r.interest.map(bn).unwrap_or("—".into()),
                     r.due.map(|d| bn(d.1)).unwrap_or("—".into()), r.end.to_string(), r.due.map(|d| d.0.to_string()).unwrap_or_default());
        }
    };
    rank("Debt due within a year, of a year's revenue ($bn)", &|r| Some(r.due?.1 / r.revenue));
    rank("Interest, of a year's revenue ($bn)", &|r| Some(r.interest? / r.revenue));
    println!("\nNo annual revenue in USD in the facts: {}", none.join(" "));
    println!("Revenue last tagged over two years ago: {}", stale.join(" "));
    println!("Left out, financials: {}", FINANCIALS.join(" "));
}

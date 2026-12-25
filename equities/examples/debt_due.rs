//! What each company's debt brings due within one, two and five fiscal
//! years (its latest complete ladder, sources::maturities), against its
//! latest fiscal year's revenue and interest (companies::revenue,
//! companies::interest_expense); and its operating and finance leases'
//! payments due within a year.
use equities::sources::maturities::{due_within, latest};

fn latest_year(rows: Vec<(chrono::NaiveDate, equities::Period, f64)>) -> Option<(chrono::NaiveDate, f64)> {
    rows.into_iter().filter(|r| r.1 == equities::Period::TwelveMonths).max_by_key(|r| r.0).map(|r| (r.0, r.2))
}

fn main() {
    let b = |x: f64| format!("{:.1}", x / 1e9);
    println!("{:<6} {:>10} {:>7} {:>7} {:>7} {:>7} {:>9} {:>8} {:>9} {:>8} {:>8}",
             "", "debt at", "1y $bn", "2y $bn", "5y $bn", "total", "revenue", "1y/rev", "interest", "lease 1y", "fin 1y");
    for t in ["ORCL", "CRWV", "MSFT", "META", "GOOGL", "AMZN", "EQIX", "DLR", "IREN", "CIFR"] {
        let debt = latest(t, "debt");
        let revenue = latest_year(equities::companies::revenue(t));
        let interest = latest_year(equities::companies::interest_expense(t));
        let lease = |k: &str| latest(t, k).map(|s| b(due_within(&s, 1))).unwrap_or_else(|| "—".into());
        match debt {
            Some(s) => {
                let one = due_within(&s, 1);
                println!("{:<6} {:>10} {:>7} {:>7} {:>7} {:>7} {:>9} {:>8} {:>9} {:>8} {:>8}", t, s.ladder.date.to_string(), b(one), b(due_within(&s, 2)),
                         b(due_within(&s, 5)), b(s.ladder.total), revenue.map(|r| b(r.1)).unwrap_or_else(|| "—".into()),
                         revenue.map(|r| format!("{:.0}%", 100.0 * one / r.1)).unwrap_or_else(|| "—".into()),
                         interest.map(|r| b(r.1)).unwrap_or_else(|| "—".into()), lease("operating lease"), lease("finance lease"));
            }
            None => println!("{:<6} {:>10} {:>7} {:>7} {:>7} {:>7} {:>9} {:>8} {:>9} {:>8} {:>8}", t, "no ladder", "—", "—", "—", "—",
                             revenue.map(|r| b(r.1)).unwrap_or_else(|| "—".into()), "—",
                             interest.map(|r| b(r.1)).unwrap_or_else(|| "—".into()), lease("operating lease"), lease("finance lease")),
        }
    }
}

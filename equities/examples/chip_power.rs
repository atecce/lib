//! The chipmakers' power drawn (their sustainability reports, as known on
//! a date) and revenue per megawatt drawn: revenue of the twelve months to
//! the power's year end (companies::revenue: statements, then XBRL facts).
use equities::Period;
fn main() {
    let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    for t in ["NVDA", "AMD", "AVGO", "QCOM", "KLAC", "INTC", "LRCX", "MU", "TXN", "GFS", "TSM"] {
        let p = equities::characteristics::power_known_at(t, date);
        let Some((end, mw)) = p.drawn else { println!("{t:<5} no power drawn known"); continue };
        let rev = equities::companies::revenue(t).into_iter()
            .filter(|r| r.1 == Period::TwelveMonths && (r.0 - end).num_days().abs() <= 45)
            .min_by_key(|r| (r.0 - end).num_days().abs()).map(|r| r.2);
        println!("{t:<5} year to {end}: {mw:>6.1} MW drawn, revenue {}, ${} m a MW", rev.map(|v| format!("${:.0}m", v / 1e6)).unwrap_or("—".into()),
                 rev.map(|v| format!("{:.1}", v / 1e6 / mw)).unwrap_or("—".into()));
    }
}

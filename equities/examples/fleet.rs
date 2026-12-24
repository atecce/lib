//! A maker's sold fleet by its vehicles' physics: a quarter's units by
//! nameplate (sources::model_sales) weighted by the EPA's wheel energy.
use equities::sources::model_sales::by;
fn main() {
    let (ticker, parent, year, quarter) = ("GM", "General Motors", 2026, 3);
    let rows: Vec<_> = by(ticker).into_iter().filter(|s| s.year == year && s.quarter == quarter && s.scope == "quarter").collect();
    let sold: Vec<(&str, u64)> = rows.iter().map(|s| (s.nameplate, s.units)).collect();
    let f = equities::vehicles::fleet(parent, year, &sold);
    println!("{parent} Q{quarter} {year}: {} units, {} matched; {:.0} Wh/mi at 65; electric {:.1}%",
             f.units, f.matched, f.wheel_wh_per_mile_65.unwrap_or(0.0), 100.0 * f.electric_share.unwrap_or(0.0));
    for (n, u, wh, ev) in &f.nameplates { println!("  {n:<28} {u:>8} {:>6} {}", wh.map(|x| format!("{x:.0}")).unwrap_or("—".into()), if *ev { "EV" } else { "" }) }
}

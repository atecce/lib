//! GM's and Ford's U.S. fleets as sold, each quarter their filings or
//! tables state: units by nameplate (sources::model_sales) weighted by the
//! EPA's energy at the wheels a mile at 65 mph (vehicles::fleet), with the
//! matched share.
use equities::sources::model_sales::by;
fn main() {
    let f = |x: Option<f64>| x.map(|v| format!("{v:.0}")).unwrap_or_else(|| "—".into());
    let mut quarters: Vec<(i32, u32)> = by("GM").iter().filter(|s| s.scope == "quarter").map(|s| (s.year, s.quarter)).collect();
    quarters.sort(); quarters.dedup();
    println!("GM (its U.S. deliveries table)");
    for (y, q) in quarters {
        let mut latest: Vec<(&str, u64, chrono::NaiveDate)> = Vec::new();
        for s in by("GM").into_iter().filter(|s| (s.year, s.quarter, s.scope) == (y, q, "quarter")) {
            match latest.iter_mut().find(|x| x.0 == s.nameplate) { Some(x) if s.filed >= x.2 => { x.1 = s.units; x.2 = s.filed } Some(_) => {} None => latest.push((s.nameplate, s.units, s.filed)) }
        }
        let sold: Vec<(&str, u64)> = latest.iter().map(|x| (x.0, x.1)).collect();
        let fl = equities::vehicles::fleet("General Motors", 2026, &sold);
        println!("  {y} Q{q}: {:>8} units, {:>4.1}% matched, {} Wh/mi at 65, electric {:.1}%", fl.units, 100.0 * fl.matched as f64 / fl.units as f64,
                 f(fl.wheel_wh_per_mile_65), 100.0 * fl.electric_share.unwrap_or(0.0));
    }
    println!("Ford (the nameplates its releases count; F-Series unmatched where Super Duty isn't stated)");
    for y in 2024..=2026 { for q in 1..=4 {
        let Some((fl, total)) = equities::companies::f::sold_fleet(y, q) else { continue };
        let share = total.map(|t| format!("{:.1}% of its {t} total", 100.0 * fl.matched as f64 / t as f64)).unwrap_or_else(|| "total not stated".into());
        println!("  {y} Q{q}: {} named units, {} matched ({share}), {} Wh/mi at 65", fl.units, fl.matched, f(fl.wheel_wh_per_mile_65));
    } }
}

//! Each automaker's 2026 lineup by the physics of its vehicles
//! (equities::vehicles).
fn main() {
    let f = |x: Option<f64>, p: usize| x.map(|v| format!("{v:.p$}")).unwrap_or_else(|| "—".into());
    println!("{:<32} {:<14} {:>6} {:>5} {:>5} {:>6} {:>5} {:>8} {:>8} {:>5}", "parent", "listing", "models", "EV", "PHEV", "lbs", "hp", "Wh/mi65", "EV Wh/mi", "mpg");
    for l in equities::vehicles::lineups(2026) {
        println!("{:<32} {:<14} {:>6} {:>5} {:>5} {:>6} {:>5} {:>8} {:>8} {:>5}", l.parent, l.listing.unwrap_or("—"), l.models, l.electric, l.plug_in,
                 f(l.lbs, 0), f(l.hp, 0), f(l.wheel_wh_per_mile_65, 0), f(l.electric_wheel_wh_per_mile_65, 0), f(l.mpg, 1));
    }
}

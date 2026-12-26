//! Tesla's fleet energy, estimated (companies::tsla::energy), and its
//! storage deployed, a year at a time.
use chrono::Datelike;
use std::collections::BTreeMap;

fn main() {
    use equities::companies::tsla::energy::{fleet, readings, storage, KWH_PER_MILE_FROM_WALL, MILES_PER_VEHICLE_YEAR};
    println!("assumed: {MILES_PER_VEHICLE_YEAR} miles a car a year, {KWH_PER_MILE_FROM_WALL} kWh a mile from the wall");
    let mut drawn: BTreeMap<i32, (f64, u32)> = BTreeMap::new();
    for r in readings() { let e = drawn.entry(r.to.year()).or_default(); e.0 += r.drawn_mwh.unwrap(); e.1 += 1 }
    let mut deployed: BTreeMap<i32, f64> = BTreeMap::new();
    for (_, to, mwh) in storage() { *deployed.entry(to.year()).or_default() += mwh }
    let f = fleet();
    println!("year  fleet at year end   fleet TWh (quarters)   storage deployed GWh");
    for (y, (mwh, n)) in drawn {
        let end = f.iter().filter(|(d, _)| d.year() == y).map(|(_, v)| *v).last().unwrap_or(0.0);
        println!("{y}  {:>10.2}m           {:>6.1} ({n})              {}", end / 1e6, mwh / 1e6,
                 deployed.get(&y).map(|g| format!("{:.1}", g / 1000.0)).unwrap_or_default());
    }
}

//! Tesla's energy, both ways (crate::energy). What its cars draw, as a
//! fleet: estimated, since Tesla reports no fleet energy. And what it
//! sells to the grid's side: the storage it deploys (Megapacks, Powerwalls;
//! operations.rs, as its decks report it).
//!
//! The fleet's draw each quarter is its vehicles on the road, times the
//! miles each drives, times the energy a mile takes from the wall:
//!
//! - Vehicles: cumulative deliveries, as the decks report them from Q4
//!   2024, and before that worked back from the latest by each quarter's
//!   deliveries (its production and deliveries releases). None are taken
//!   off the road: the fleet is young, and its losses aren't reported.
//! - Miles: `MILES_PER_VEHICLE_YEAR`, an assumption. Americans average
//!   about 13,000 a year; Europe's and China's drivers fewer.
//! - Energy a mile: `KWH_PER_MILE_FROM_WALL`, an assumption. EPA ratings
//!   are about 0.25 to 0.29 kWh a mile for a Model 3 or Y; charging losses,
//!   highway speeds, heating and cold add 15 to 30% from the wall (one
//!   owner's year, 32,000 miles, came to about 0.34).
//!
//! An estimate, then (Basis::Estimated), with both assumptions named.

use super::filed_vehicles::{deliveries, deliveries_in_letters};
use super::filed_vehicles_in_prose::deliveries_in_prose;
use super::operations::QUARTERS;
use crate::energy::{Basis, Reading};
use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;

/// Miles a Tesla drives a year, assumed.
pub const MILES_PER_VEHICLE_YEAR: f64 = 12_000.0;
/// Energy a mile takes from the wall (kWh), assumed.
pub const KWH_PER_MILE_FROM_WALL: f64 = 0.30;

/// Each quarter's deliveries (its last day, vehicles): the releases'
/// tables, else their letters', else their prose.
fn quarterly_deliveries() -> BTreeMap<NaiveDate, f64> {
    let mut by: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for set in [deliveries_in_prose(), deliveries_in_letters(), deliveries()] {
        for v in set {
            if v.p == crate::Period::ThreeMonths { if let Some(t) = v.total { by.insert(v.date, t); } }
        }
    }
    by
}

/// The vehicles delivered, all time, at each quarter's end: reported where
/// the decks report it, worked back from the earliest reported before.
pub fn fleet() -> BTreeMap<NaiveDate, f64> {
    let q = quarterly_deliveries();
    let reported: BTreeMap<NaiveDate, f64> = QUARTERS.iter().filter_map(|x| x.cumulative_deliveries_m.map(|m| (x.date, m * 1e6))).collect();
    let mut out = reported.clone();
    let Some((&anchor, &at)) = reported.iter().next() else { return out };
    // Back from the anchor: the quarter before has this quarter's
    // deliveries fewer.
    // Only as far back as every quarter's deliveries are read: past a
    // missing one, the count would be the missing cars too many.
    let mut cum = at;
    let mut later = anchor;
    for (&date, &delivered) in q.range(..=anchor).rev() {
        if (later - date).num_days() > 95 { break }
        out.entry(date).or_insert(cum);
        cum -= delivered;
        later = date;
        if cum <= 0.0 { break }
    }
    out
}

/// The day before the quarter that ends on `end` began.
fn quarter_start(end: NaiveDate) -> NaiveDate {
    let m = end.month() - 2;
    NaiveDate::from_ymd_opt(end.year(), m, 1).unwrap()
}

/// Each quarter's fleet draw: its average vehicles on the road (the
/// quarter's start's and end's), times a quarter's miles, times the energy
/// a mile; oldest first.
pub fn readings() -> Vec<Reading> {
    let fleet = fleet();
    let ends: Vec<_> = fleet.keys().copied().collect();
    ends.windows(2).map(|w| {
        let vehicles = (fleet[&w[0]] + fleet[&w[1]]) / 2.0;
        let mut r = Reading { from: quarter_start(w[1]), to: w[1], scope: "vehicle fleet", drawn_mw: None, drawn_mwh: None,
                              drawn: Basis::Estimated, capacity_mw: None, cost_usd: None, cents_per_kwh: None };
        let mwh = vehicles * MILES_PER_VEHICLE_YEAR * r.hours() / (365.25 * 24.0) * KWH_PER_MILE_FROM_WALL / 1000.0;
        r.drawn_mwh = Some(mwh);
        r.drawn_mw = Some(mwh / r.hours());
        r
    }).collect()
}

/// Its storage deployed each quarter (MWh), as its decks report it.
pub fn storage() -> Vec<(NaiveDate, NaiveDate, f64)> {
    QUARTERS.iter().filter_map(|q| q.storage_gwh.map(|g| (quarter_start(q.date), q.date, g * 1000.0))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fleet grows quarter by quarter, and reaches the 10.2 million the
    /// Q3 2026 deck reports.
    #[test]
    fn fleet_grows_to_reported() {
        let f = fleet();
        assert!(f.values().zip(f.values().skip(1)).all(|(a, b)| a <= b));
        assert_eq!(f[&NaiveDate::from_ymd_opt(2026, 9, 30).unwrap()], 10.2e6);
    }

    /// Q3 2026: about 10 million cars at 3,000 miles each and 0.30 kWh a
    /// mile, about 9 million MWh in the quarter (some 36 TWh a year, as
    /// much as Microsoft's electricity).
    #[test]
    fn q3_2026() {
        let r = readings().into_iter().find(|r| r.to == NaiveDate::from_ymd_opt(2026, 9, 30).unwrap()).unwrap();
        let mwh = r.drawn_mwh.unwrap();
        assert!(mwh > 8.5e6 && mwh < 9.5e6, "{mwh}");
    }

    /// Storage deployed in Q3 2026: 13.7 GWh.
    #[test]
    fn storage_q3_2026() {
        assert!(storage().iter().any(|&(_, to, mwh)| to == NaiveDate::from_ymd_opt(2026, 9, 30).unwrap() && mwh == 13_700.0));
    }
}

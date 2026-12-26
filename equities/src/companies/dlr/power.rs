//! Digital Realty's power: the DLR Share of White Space IT Load, "uninterruptible
//! power systems backed utility power in megawatts dedicated to Digital
//! Realty's operated data center capacity", excluding capacity under or held
//! for development, by region, as its 10-Q states it (Item 2, its data center
//! portfolio). Capacity operating, not power drawn.
//!
//! 10-Q for the quarter ended 30 September 2026 (0001104659-26-120710, filed
//! 30 October 2026): Americas 1,453 MW, EMEA 870, APAC 232, consolidated
//! 2,555 (311 data centers, 90.7% occupied); at 31 December 2025, 1,324, 822,
//! 217 and 2,363 (310 data centers, 89.3%). "Total amounts may differ due to
//! rounding."

use chrono::NaiveDate;
use crate::energy::{Basis, Reading, Site};

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

fn active(on: NaiveDate, mw: f64) -> Reading {
    Reading { from: on, to: on, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
              capacity_mw: Some(mw), cost_usd: None, cents_per_kwh: None }
}

/// The consolidated White Space IT Load at each date its filings state.
pub fn readings() -> Vec<Reading> {
    vec![active(d(2025, 12, 31), 2_363.0), active(d(2026, 9, 30), 2_555.0)]
}

/// Its regions, each a site of the table (operated, White Space IT Load).
pub fn sites() -> Vec<Site> {
    let mut v = Vec::new();
    for (on, rows) in [(d(2025, 12, 31), [("Americas", 1_324.0), ("EMEA", 822.0), ("APAC", 217.0)]),
                       (d(2026, 9, 30), [("Americas", 1_453.0), ("EMEA", 870.0), ("APAC", 232.0)])] {
        for (region, mw) in rows {
            v.push(Site { as_of: on, name: region, region, country: "", mw: Some(mw), status: Some("operating") });
        }
    }
    v
}

#[cfg(test)]
mod tests {
    /// The regions add up to the consolidated figure, within rounding.
    #[test]
    fn regions_add_up() {
        for r in super::readings() {
            let sum: f64 = super::sites().iter().filter(|s| s.as_of == r.to).filter_map(|s| s.mw).sum();
            assert!((sum - r.capacity_mw.unwrap()).abs() <= 2.0, "{} {sum}", r.to);
        }
    }
}

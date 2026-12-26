//! Iron Mountain's data center power, a segment of a records-storage
//! company: its 2025 10-K (0001020569-26-000013, Part I): "As of December 31,
//! 2025, we had 488 MW of leasable capacity with an additional 852 MW under
//! construction or held for development", 1,340 MW potential in all.
//!
//! Scoped "data center segment, leasable", not "data centers, active": the
//! company's revenue is mostly storage, so its revenue a megawatt
//! (characteristics::power_known_at reads only "active" capacity) would mean
//! nothing; the reading is kept for the segment's own figures.

use chrono::NaiveDate;
use crate::energy::{Basis, Reading};

pub fn readings() -> Vec<Reading> {
    let on = NaiveDate::from_ymd_opt(2025, 12, 31).unwrap();
    vec![Reading { from: on, to: on, scope: "data center segment, leasable", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                   capacity_mw: Some(488.0), cost_usd: None, cents_per_kwh: None }]
}

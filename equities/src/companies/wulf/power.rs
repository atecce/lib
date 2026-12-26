//! TeraWulf's power operating, as its 10-Q states it: for the quarter ended
//! 30 September 2026 (0001628280-26-071671, filed 6 November 2026), "the Lake
//! Mariner Data Campus had 102 MW of energized critical IT HPC capacity and
//! 145 MW of legacy bitcoin mining capacity": 247 MW operating. The
//! Abernathy joint venture (168 MW critical IT) and the Kentucky campuses
//! weren't stated as energized.

use chrono::NaiveDate;
use crate::energy::{Basis, Reading, Site};

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

pub fn readings() -> Vec<Reading> {
    let on = d(2026, 9, 30);
    vec![Reading { from: on, to: on, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                   capacity_mw: Some(102.0 + 145.0), cost_usd: None, cents_per_kwh: None }]
}

pub fn sites() -> Vec<Site> {
    let on = d(2026, 9, 30);
    vec![
        Site { as_of: on, name: "Lake Mariner, HPC", region: "New York", country: "US", mw: Some(102.0), status: Some("operating") },
        Site { as_of: on, name: "Lake Mariner, bitcoin mining", region: "New York", country: "US", mw: Some(145.0), status: Some("operating") },
    ]
}

//! Cipher Mining's power operating, as its 10-Q states it: for the quarter
//! ended 30 September 2026 (0001819989-26-000050, filed 2 November 2026), "we
//! currently operate approximately 207 MW of capacity at one bitcoin mining
//! data center in Texas" (the Odessa Facility, fixed-price power under a
//! PPA); the HPC sites (Barber Lake 300 MW for Fluidstack, Stingray 100 MW)
//! were being built, not operating.

use chrono::NaiveDate;
use crate::energy::{Basis, Reading, Site};

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

pub fn readings() -> Vec<Reading> {
    let on = d(2026, 9, 30);
    vec![Reading { from: on, to: on, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                   capacity_mw: Some(207.0), cost_usd: None, cents_per_kwh: None }]
}

pub fn sites() -> Vec<Site> {
    let on = d(2026, 9, 30);
    vec![
        Site { as_of: on, name: "Odessa", region: "Texas", country: "US", mw: Some(207.0), status: Some("operating") },
        Site { as_of: on, name: "Barber Lake", region: "Texas", country: "US", mw: Some(300.0), status: Some("under construction") },
        Site { as_of: on, name: "Stingray", region: "Texas", country: "US", mw: Some(100.0), status: Some("under construction") },
    ]
}

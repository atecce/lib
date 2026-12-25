//! Applied Digital's power operating, as its 10-Q states it: for the quarter
//! ended 31 August 2026 (0001144879-26-000059, filed 7 October 2026), "our
//! 106 MW facility in Jamestown, North Dakota and our 180 MW facility in
//! Ellendale, North Dakota continue to operate at full capacity" (hosting),
//! and the first HPC data center at Polaris Forge 1 (100 MW) was operating;
//! the second (150 MW) "began commencing operations" in the quarter and was
//! full only by the filing, so it's left out of the quarter's figure, which
//! is therefore a floor: 386 MW.

use chrono::NaiveDate;
use crate::energy::{Basis, Reading, Site};

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

pub fn readings() -> Vec<Reading> {
    let on = d(2026, 8, 31);
    vec![Reading { from: on, to: on, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                   capacity_mw: Some(106.0 + 180.0 + 100.0), cost_usd: None, cents_per_kwh: None }]
}

pub fn sites() -> Vec<Site> {
    let on = d(2026, 8, 31);
    vec![
        Site { as_of: on, name: "Jamestown", region: "North Dakota", country: "US", mw: Some(106.0), status: Some("operating") },
        Site { as_of: on, name: "Ellendale", region: "North Dakota", country: "US", mw: Some(180.0), status: Some("operating") },
        Site { as_of: on, name: "Polaris Forge 1, first building", region: "North Dakota", country: "US", mw: Some(100.0), status: Some("operating") },
        Site { as_of: on, name: "Polaris Forge 1, second building", region: "North Dakota", country: "US", mw: Some(150.0), status: Some("commencing") },
    ]
}

//! CleanSpark's power operating, as its 10-K states it (fiscal 2026,
//! 0001193125-26-476040, filed 24 November 2026), site by site, each "a
//! developed data center infrastructure backed by" so many MW at 30
//! September 2026: Georgia about 633 MW, Mississippi about 63, Tennessee
//! 209, Wyoming about 110 (operational hashrate behind each), 1,015 MW in
//! all. Its contracted capacity, about 1,818 MW, less what wasn't yet
//! operating (585 MW in Texas, 218 MW elsewhere: the table's note) is the
//! same 1,015.
//!
//! Not the results release's "86 MW of currently energized, grid-connected
//! power" (0001193125-26-475677): that's one site, Washington, Georgia,
//! under a site heading, which the releases reader took for the company's
//! total; so CleanSpark's readings are this module's alone.

use chrono::NaiveDate;
use crate::energy::{Basis, Reading, Site};

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

pub fn readings() -> Vec<Reading> {
    let on = d(2026, 9, 30);
    vec![Reading { from: on, to: on, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                   capacity_mw: Some(sites().iter().filter(|s| s.status == Some("operating")).filter_map(|s| s.mw).sum()),
                   cost_usd: None, cents_per_kwh: None }]
}

pub fn sites() -> Vec<Site> {
    let on = d(2026, 9, 30);
    vec![
        Site { as_of: on, name: "Georgia", region: "Georgia", country: "US", mw: Some(633.0), status: Some("operating") },
        Site { as_of: on, name: "Mississippi", region: "Mississippi", country: "US", mw: Some(63.0), status: Some("operating") },
        Site { as_of: on, name: "Tennessee", region: "Tennessee", country: "US", mw: Some(209.0), status: Some("operating") },
        Site { as_of: on, name: "Wyoming", region: "Wyoming", country: "US", mw: Some(110.0), status: Some("operating") },
        Site { as_of: on, name: "Texas (Sealy, Brazoria)", region: "Texas", country: "US", mw: Some(585.0), status: Some("contracted, not operating") },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 633 + 63 + 209 + 110 = 1,015 MW operating; the 10-K's 1,818 MW
    /// contracted less 585 and 218 not yet operating is the same.
    #[test]
    fn operating() {
        assert_eq!(readings()[0].capacity_mw, Some(1015.0));
        assert_eq!(1818.0 - 585.0 - 218.0, 1015.0);
    }
}

//! What IREN's machines drew, month by month, from its monthly updates
//! (monthly.rs), as crate::energy reads a company: not its capacity (the
//! megawatts it has connected) but its use.
//!
//! Reported where the update gives it ("Renewable energy usage (MW)", June
//! 2022 to September 2024). Otherwise estimated: a miner's power is its
//! hashrate times its efficiency (1 EH/s at 1 J/TH is 10¹⁸ hashes a second
//! at 10⁻¹² joules each, 1 MW), so the month's average operating hashrate
//! (after curtailment and outages) times the installed fleet's efficiency,
//! as the update states it (carried forward from the last month that did),
//! is the average power its miners drew.
//!
//! Not counted: the AI cloud GPUs (under 0.5% of its capacity in these
//! months, by its own account). The cost is mining's net electricity (after
//! demand response credits).

use super::monthly;
use crate::energy::{Basis, Reading, Site};
use chrono::{Datelike, NaiveDate};

/// The last day of the month that begins on `month`.
fn month_end(month: NaiveDate) -> NaiveDate {
    let next = if month.month() == 12 { NaiveDate::from_ymd_opt(month.year() + 1, 1, 1) } else { NaiveDate::from_ymd_opt(month.year(), month.month() + 1, 1) };
    next.unwrap().pred_opt().unwrap()
}

/// Every month reported: its miners' draw (reported, else estimated), its
/// capacity operating, its electricity bill; oldest first.
pub fn readings() -> Vec<Reading> {
    let mut efficiency = None;
    monthly::months().iter().map(|m| {
        efficiency = m.j_per_th.or(efficiency);
        let estimated = m.operating_ehs.zip(efficiency).map(|(ehs, j)| ehs * j);
        let (drawn_mw, drawn) = match m.usage_mw {
            Some(mw) => (Some(mw), Basis::Reported),
            None => (estimated, Basis::Estimated),
        };
        let mut r = Reading { from: m.month, to: month_end(m.month), scope: "miners", drawn_mw, drawn_mwh: None, drawn,
                              capacity_mw: m.mw_operating, cost_usd: m.mining_electricity_m.map(|c| c * 1e6), cents_per_kwh: None };
        r.drawn_mwh = r.drawn_mw.map(|mw| mw * r.hours());
        // Dollars a MWh, a tenth of it cents a kWh.
        r.cents_per_kwh = r.cost_usd.zip(r.drawn_mwh).map(|(c, e)| c / e / 10.0);
        r
    }).collect()
}

/// Its data center capacity operating, AI cloud and mining together, as
/// its 10-Q states it ("data centers, active", for revenue a megawatt): for
/// the quarter ended 30 September 2026 (0001878848-26-000066, filed 5
/// November 2026), "our operating AI Cloud capacity represented approximately
/// 93MW" and "our installed Bitcoin mining capacity was approximately 7.9
/// EH/s, representing approximately 180MW of data center capacity": 273 MW.
pub fn active() -> Vec<Reading> {
    let on = NaiveDate::from_ymd_opt(2026, 9, 30).unwrap();
    vec![Reading { from: on, to: on, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                   capacity_mw: Some(93.0 + 180.0), cost_usd: None, cents_per_kwh: None }]
}

/// Its data centers as each monthly update listed them.
pub fn sites() -> Vec<Site> {
    monthly::sites().iter().map(|s| Site {
        as_of: s.month, name: s.site, region: s.region, country: s.country, mw: s.mw, status: s.status,
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(y: i32, m: u32) -> Reading {
        readings().into_iter().find(|d| d.from == NaiveDate::from_ymd_opt(y, m, 1).unwrap()).unwrap()
    }

    /// November 2024, estimated: 19.7 EH/s at 15 J/TH is 295.5 MW, 212,760
    /// MWh over its 720 hours; $8.6m on that is about 4.0 cents a kWh, above
    /// Childress's 2.96 (the British Columbia sites' hydro costs more).
    #[test]
    fn november_2024_estimated() {
        let d = month(2024, 11);
        assert_eq!(d.drawn, Basis::Estimated);
        assert!((d.drawn_mw.unwrap() - 295.5).abs() < 0.01);
        assert!((d.drawn_mwh.unwrap() - 212_760.0).abs() < 1.0);
        assert!((d.cents_per_kwh.unwrap() - 4.04).abs() < 0.01);
    }

    /// June 2024, reported: 246 MW, as the update says.
    #[test]
    fn june_2024_reported() {
        let d = month(2024, 6);
        assert_eq!((d.drawn, d.drawn_mw), (Basis::Reported, Some(246.0)));
    }

    /// Every draw is under the capacity operating that month (where both
    /// are known): use, not capacity.
    #[test]
    fn under_capacity() {
        for d in readings() {
            if let (Some(mw), Some(cap)) = (d.drawn_mw, d.capacity_mw) {
                assert!(mw <= cap, "{}: {mw} MW drawn of {cap}", d.from);
            }
        }
    }

    /// crate::energy finds it.
    #[test]
    fn found_by_ticker() {
        let (readings, sites) = crate::energy::of("iren").unwrap();
        assert!(!readings.is_empty() && !sites.is_empty());
    }
}

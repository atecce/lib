//! What IREN's machines drew, month by month, from its monthly updates
//! (monthly.rs), as crate::energy reads a company: not its capacity (the
//! megawatts it has connected) but its use. A miner's power is its hashrate
//! times its efficiency: 1 EH/s at 1 J/TH is 10¹⁸ hashes a second at 10⁻¹²
//! joules each, 1 MW. So the month's average operating hashrate (after
//! curtailment and outages) times the fleet's efficiency is the average
//! power its miners drew, and that times the month's hours its energy. The
//! efficiency is the installed fleet's, as the update states it (carried
//! forward from the last month that did): the machines running are the
//! fleet, near enough. An estimate, then (Basis::Estimated).
//!
//! Not counted: the AI cloud GPUs (under 0.5% of its capacity in these
//! months, by its own account), cooling and the rest of a site's overhead.
//! The cost is mining's net electricity (after demand response credits).

use super::monthly;
use crate::energy::{Basis, Month, Site};
use chrono::{Datelike, NaiveDate};

/// The hours in the month that begins on `month`.
fn hours(month: NaiveDate) -> f64 {
    let next = if month.month() == 12 { NaiveDate::from_ymd_opt(month.year() + 1, 1, 1) } else { NaiveDate::from_ymd_opt(month.year(), month.month() + 1, 1) };
    (next.unwrap() - month).num_days() as f64 * 24.0
}

/// Every month reported, with the efficiency known by then: its miners'
/// draw where the update gives the operating hashrate, its capacity
/// operating, its electricity bill; oldest first.
pub fn months() -> Vec<Month> {
    let mut efficiency = None;
    monthly::months().iter().map(|m| {
        efficiency = m.j_per_th.or(efficiency);
        let drawn_mw = m.operating_ehs.zip(efficiency).map(|(ehs, j)| ehs * j);
        let drawn_mwh = drawn_mw.map(|mw| mw * hours(m.month));
        let cost_usd = m.mining_electricity_m.map(|c| c * 1e6);
        // Dollars a MWh, a tenth of it cents a kWh.
        let cents_per_kwh = cost_usd.zip(drawn_mwh).map(|(c, e)| c / e / 10.0);
        Month { month: m.month, drawn_mw, drawn_mwh, drawn: Basis::Estimated, capacity_mw: m.mw_operating, cost_usd, cents_per_kwh }
    }).collect()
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

    /// November 2024: 19.7 EH/s at 15 J/TH is 295.5 MW, 212,760 MWh over
    /// its 720 hours; $8.6m on that is about 4.0 cents a kWh, above
    /// Childress's 2.96 (the British Columbia sites' hydro costs more).
    #[test]
    fn november_2024() {
        let d = months().into_iter().find(|d| d.month == NaiveDate::from_ymd_opt(2024, 11, 1).unwrap()).unwrap();
        assert!((d.drawn_mw.unwrap() - 295.5).abs() < 0.01);
        assert!((d.drawn_mwh.unwrap() - 212_760.0).abs() < 1.0);
        assert!((d.cents_per_kwh.unwrap() - 4.04).abs() < 0.01);
    }

    /// Every draw is under the capacity operating that month (where both
    /// are known): use, not capacity.
    #[test]
    fn under_capacity() {
        for d in months() {
            if let (Some(mw), Some(cap)) = (d.drawn_mw, d.capacity_mw) {
                assert!(mw <= cap, "{}: {mw} MW drawn of {cap}", d.month);
            }
        }
    }

    /// crate::energy finds it.
    #[test]
    fn found_by_ticker() {
        let (months, sites) = crate::energy::of("iren").unwrap();
        assert!(!months.is_empty() && !sites.is_empty());
    }
}

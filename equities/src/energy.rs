//! Energy as a company's variable cost: what a data center company (a
//! Bitcoin miner, an AI cloud, a hyperscaler) draws from the grid, against
//! what it has connected, and what it pays for it. For these companies
//! electricity is the cost of goods sold, and the megawatts they can
//! energize the limit on what they can sell; so their power is read the way
//! a manufacturer's units are.
//!
//! General: the types, and `of` to find a company's readings. Particular:
//! where each company's come from. IREN's monthly updates
//! (companies::iren::energy: reported usage, else hashrate times
//! efficiency); the hyperscalers' and Apple's sustainability reports, a
//! year at a time (sources::sustainability). Each reading says its period,
//! its scope and whether it's reported or estimated.

use chrono::NaiveDate;

/// How a figure was had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// As the company reports it.
    Reported,
    /// Worked out from what it reports (hashrate times efficiency; GPUs
    /// times their rated power), as the module that reads it explains.
    Estimated,
}

/// A period's power, from its first day to its last: drawn (average MW,
/// and the energy in MWh), connected (the capacity operating at its end,
/// MW), and what the energy cost (US dollars, and cents a kWh over the
/// energy drawn), where known. `scope`: what it covers ("miners", "data
/// centers", "electricity", "total energy").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub scope: &'static str,
    pub drawn_mw: Option<f64>,
    pub drawn_mwh: Option<f64>,
    pub drawn: Basis,
    pub capacity_mw: Option<f64>,
    pub cost_usd: Option<f64>,
    pub cents_per_kwh: Option<f64>,
}

impl Reading {
    /// The hours from its first day through its last.
    pub fn hours(&self) -> f64 { ((self.to - self.from).num_days() + 1) as f64 * 24.0 }
}

/// A site as reported on a day: where it is, its megawatts, and whether
/// it's operating or still being built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub as_of: NaiveDate,
    pub name: &'static str,
    pub region: &'static str,
    pub country: &'static str,
    pub mw: Option<f64>,
    pub status: Option<&'static str>,
}

/// A company's energy readings (its own modules', or else the active
/// power its results releases state; then its sustainability reports'
/// years), oldest first within each scope, and its sites as each report
/// listed them; None for a company the library hasn't read for energy.
pub fn of(ticker: &str) -> Option<(Vec<Reading>, Vec<Site>)> {
    let (mut readings, sites) = match ticker.to_uppercase().as_str() {
        "IREN" => {
            let mut r = crate::companies::iren::energy::readings();
            r.extend(crate::companies::iren::energy::active());
            (r, crate::companies::iren::energy::sites())
        }
        "TSLA" => (crate::companies::tsla::energy::readings(), Vec::new()),
        "CRWV" => (crate::companies::crwv::energy::readings(), Vec::new()),
        // Hosts whose filings state their capacity operating (companies::
        // <ticker>::power), then what their releases add.
        "APLD" => with_releases(ticker, crate::companies::apld::power::readings(), crate::companies::apld::power::sites()),
        "CIFR" => with_releases(ticker, crate::companies::cifr::power::readings(), crate::companies::cifr::power::sites()),
        // Its releases state a site's power as if the whole's: its own alone.
        "CLSK" => (crate::companies::clsk::power::readings(), crate::companies::clsk::power::sites()),
        "DLR" => with_releases(ticker, crate::companies::dlr::power::readings(), crate::companies::dlr::power::sites()),
        "IRM" => with_releases(ticker, crate::companies::irm::power::readings(), Vec::new()),
        "WULF" => with_releases(ticker, crate::companies::wulf::power::readings(), crate::companies::wulf::power::sites()),
        _ => (from_releases(ticker), Vec::new()),
    };
    readings.extend(crate::sources::sustainability::of(ticker).into_iter().map(|r| {
        let mut x = Reading { from: r.from, to: r.to, scope: r.scope, drawn_mw: None, drawn_mwh: Some(r.mwh), drawn: Basis::Reported,
                              capacity_mw: None, cost_usd: None, cents_per_kwh: None };
        x.drawn_mw = Some(r.mwh / x.hours());
        x
    }));
    if readings.is_empty() && sites.is_empty() { None } else { Some((readings, sites)) }
}

/// A company's own readings and sites, and its releases' after them.
fn with_releases(ticker: &str, mut readings: Vec<Reading>, sites: Vec<Site>) -> (Vec<Reading>, Vec<Site>) {
    readings.extend(from_releases(ticker));
    (readings, sites)
}

/// The active power a company's results releases state (sources::releases,
/// each release's total, not what it expects), as capacity readings at the
/// quarter's end before each release.
fn from_releases(ticker: &str) -> Vec<Reading> {
    use chrono::Datelike;
    use crate::sources::releases::{totals, Measure};
    totals(ticker, Measure::ActivePower).into_iter().map(|(filed, mw)| {
        // The quarter's end before the release: the last day of the month
        // before the calendar quarter it's filed in.
        let q = (filed.month() - 1) / 3 * 3 + 1;
        let end = NaiveDate::from_ymd_opt(filed.year(), q, 1).unwrap() - chrono::Duration::days(1);
        Reading { from: end, to: end, scope: "data centers, active", drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                  capacity_mw: Some(mw), cost_usd: None, cents_per_kwh: None }
    }).collect()
}

/// What a company put on the grid's side in a period (MWh): energy storage
/// deployed (Tesla's Megapacks and Powerwalls), as it reports it. Capacity
/// sold, not energy drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deployment {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub scope: &'static str,
    pub mwh: f64,
}

/// A company's deployments, oldest first (Tesla's storage first).
pub fn deployed(ticker: &str) -> Vec<Deployment> {
    match ticker.to_uppercase().as_str() {
        "TSLA" => crate::companies::tsla::energy::storage().into_iter()
            .map(|(from, to, mwh)| Deployment { from, to, scope: "storage", mwh }).collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    /// Microsoft's fiscal 2025: 37.0 million MWh over 365 days is about
    /// 4,227 MW drawn on average, the year round.
    #[test]
    fn microsoft_fiscal_2025() {
        let (r, _) = super::of("msft").unwrap();
        let fy25 = r.iter().find(|x| x.to == chrono::NaiveDate::from_ymd_opt(2025, 6, 30).unwrap()).unwrap();
        assert!((fy25.drawn_mw.unwrap() - 4226.8).abs() < 1.0);
        assert!(super::of("amzn").is_none());
    }

    /// The hosts' capacity operating, as their 10-Qs state it, reaches the
    /// characteristic (power_known_at reads "data centers, active"), known
    /// 45 days after the quarter; Iron Mountain's data center segment
    /// doesn't (its revenue is mostly storage).
    #[test]
    fn hosts_capacity() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        let cap = |t: &str| crate::characteristics::power_known_at(t, date).capacity.map(|x| x.1);
        assert_eq!(cap("DLR"), Some(2_555.0));
        assert_eq!(cap("IREN"), Some(273.0));
        assert_eq!(cap("CIFR"), Some(207.0));
        assert_eq!(cap("WULF"), Some(247.0));
        assert_eq!(cap("APLD"), Some(386.0));
        assert_eq!(cap("IRM"), None);
        assert!(super::of("irm").unwrap().0.iter().any(|r| r.capacity_mw == Some(488.0)));
        // Before the 10-Q's quarter was 45 days old, DLR's last known was the year-end's.
        assert_eq!(crate::characteristics::power_known_at("DLR", chrono::NaiveDate::from_ymd_opt(2026, 10, 15).unwrap()).capacity.map(|x| x.1), Some(2_363.0));
    }
}

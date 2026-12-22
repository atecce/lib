//! Energy as a company's variable cost: what a data center company (a
//! Bitcoin miner, an AI cloud) draws from the grid, against what it has
//! connected, and what it pays for it. For these companies electricity is
//! the cost of goods sold, and the megawatts they can energize the limit on
//! what they can sell; so their power is read the way a manufacturer's
//! units are.
//!
//! General: the types, and `of` to find a company's readings. Particular:
//! each company module says how its readings are had from what it reports
//! (IREN's from its monthly updates' hashrate and efficiency:
//! companies::iren::energy), and says whether a figure is reported or
//! estimated from others.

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

/// A month's power: drawn (average MW, and the energy in MWh), connected
/// (the capacity operating at month end, MW), and what the energy cost
/// (US dollars, and cents a kWh over the energy drawn), where known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Month {
    pub month: NaiveDate,
    pub drawn_mw: Option<f64>,
    pub drawn_mwh: Option<f64>,
    pub drawn: Basis,
    pub capacity_mw: Option<f64>,
    pub cost_usd: Option<f64>,
    pub cents_per_kwh: Option<f64>,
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

/// A company's energy readings, oldest first, and its sites as each report
/// listed them; None for a company the library hasn't read for energy.
pub fn of(ticker: &str) -> Option<(Vec<Month>, Vec<Site>)> {
    match ticker.to_uppercase().as_str() {
        "IREN" => Some((crate::companies::iren::energy::months(), crate::companies::iren::energy::sites())),
        _ => None,
    }
}

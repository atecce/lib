//! Utilities: who they are, whose (their parent's ticker), their grid
//! zone where lib reads one (crate::sources::grid), a place for a map (the
//! territory's approximate center), and their sales by class from their
//! parents' 10-Ks (utility_sales.rs).
//!
//! What it shows first: MidAmerican Energy's industrial sales (Iowa's data
//! center campuses) went from 11.5 TWh in 2015 to 20.1 in 2025 with its
//! homes and businesses flat; PECO's shrank.

pub use super::utility_sales::{Sales, SALES};

/// A utility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Utility {
    /// As its parent's 10-K names it (the sales' key).
    pub name: &'static str,
    pub full_name: &'static str,
    pub parent: &'static str,
    pub ticker: &'static str,
    /// Its zone in crate::sources::grid, where read.
    pub zone: Option<&'static str>,
    pub lat: f64,
    pub lon: f64,
}

const fn u(name: &'static str, full_name: &'static str, parent: &'static str, ticker: &'static str, zone: Option<&'static str>, lat: f64, lon: f64) -> Utility {
    Utility { name, full_name, parent, ticker, zone, lat, lon }
}

/// Every utility read.
pub static UTILITIES: &[Utility] = &[
    u("PECO", "PECO Energy", "Exelon", "EXC", Some("PJM:PE"), 40.0, -75.25),
    u("DPL Delaware", "Delmarva Power (Delaware)", "Exelon", "EXC", Some("PJM:DPL"), 39.2, -75.55),
    u("ACE", "Atlantic City Electric", "Exelon", "EXC", Some("PJM:AE"), 39.45, -74.75),
    u("MidAmerican Energy", "MidAmerican Energy (Iowa)", "Berkshire Hathaway Energy", "BRK-B", None, 41.9, -93.4),
    u("PacifiCorp", "PacifiCorp (Pacific Power, Rocky Mountain Power)", "Berkshire Hathaway Energy", "BRK-B", None, 42.5, -116.0),
    u("Nevada Power", "Nevada Power (NV Energy)", "Berkshire Hathaway Energy", "BRK-B", Some("NEVP"), 36.2, -115.2),
    u("Sierra Pacific", "Sierra Pacific Power (NV Energy)", "Berkshire Hathaway Energy", "BRK-B", None, 39.5, -119.8),
];

/// Every utility's yearly deliveries by class from the EIA-861 (251 that
/// delivered at least 2 TWh in some year, 2015 on): utility_eia861.rs.
pub use super::utility_eia861::{Year as EiaYear, YEARS as EIA_YEARS};

/// A utility's EIA-861 years by its EIA number, oldest first.
pub fn eia(id: u32) -> Vec<EiaYear> {
    EIA_YEARS.iter().filter(|y| y.id == id).copied().collect()
}

/// The EIA's utilities, each once (its latest name), by number.
pub fn eia_utilities() -> Vec<EiaYear> {
    let mut out: Vec<EiaYear> = Vec::new();
    for y in EIA_YEARS {
        match out.last_mut() {
            Some(last) if last.id == y.id => *last = *y,
            _ => out.push(*y),
        }
    }
    out
}

/// A utility's sales, oldest first.
pub fn sales(name: &str) -> Vec<Sales> {
    SALES.iter().filter(|s| s.utility == name).copied().collect()
}

#[cfg(test)]
mod tests {
    /// Every utility with sales has a place, and MidAmerican's industrial
    /// sales grew by more than half from 2015 to 2025.
    #[test]
    fn places_and_midamerican() {
        for s in super::SALES { assert!(super::UTILITIES.iter().any(|u| u.name == s.utility), "{}", s.utility) }
        let at = |y| super::sales("MidAmerican Energy").into_iter().find(|s| s.year == y && s.class == "Industrial").unwrap().gwh;
        assert!(at(2025) > 1.5 * at(2015));
    }

    /// The EIA's figure and the 10-K's agree: MidAmerican Energy (EIA
    /// 12341), 2025, total retail.
    #[test]
    fn eia_agrees_with_the_10k() {
        let eia = super::eia(12341).into_iter().find(|y| y.year == 2025).unwrap().total_mwh / 1000.0;
        let tenk = super::sales("MidAmerican Energy").into_iter().find(|s| s.year == 2025 && s.class == "Total retail").unwrap().gwh;
        assert!((eia / tenk - 1.0).abs() < 0.001, "{eia} against {tenk}");
        assert!(super::eia_utilities().len() > 200);
    }
}

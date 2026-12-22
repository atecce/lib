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
}

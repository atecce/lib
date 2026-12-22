//! The grid's demand, zone by zone, from the EIA's hourly grid monitor
//! (Form EIA-930: perl/eia930.pl fetches it, perl/grid_rs.pl sums it into
//! grid_years.rs): each balancing authority's, and PJM's utility zones'
//! within it, a year at a time. A public federal source.
//!
//! Where data centers land shows here first: Dominion's zone in Virginia
//! used 102 TWh in 2019 and about 140 in 2026; PECO's around Philadelphia
//! stayed near 38.
//!
//! Each zone's place is an approximate center of its territory, for a map's
//! marker, not a boundary.

/// A balancing authority, or a zone within one ("PJM:PE").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub code: &'static str,
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
}

/// A zone's year: its energy (MWh), average and peak demand (MW), the hours
/// read, and the hours dropped as impossible (over ten times the zone's
/// median, or below zero: the EIA's series carry a few).
pub use super::grid_years::{Year, YEARS};

const fn z(code: &'static str, name: &'static str, lat: f64, lon: f64) -> Zone { Zone { code, name, lat, lon } }

/// Every zone read.
pub static ZONES: &[Zone] = &[
    // PJM's utility zones.
    z("PJM:AE", "Atlantic City Electric", 39.45, -74.75),
    z("PJM:AEP", "American Electric Power", 39.5, -82.4),
    z("PJM:AP", "Allegheny Power (FirstEnergy)", 39.6, -79.9),
    z("PJM:ATSI", "FirstEnergy Ohio (ATSI)", 41.2, -81.5),
    z("PJM:BC", "Baltimore Gas & Electric", 39.3, -76.6),
    z("PJM:CE", "Commonwealth Edison", 41.8, -88.1),
    z("PJM:DAY", "Dayton Power & Light (AES Ohio)", 39.8, -84.2),
    z("PJM:DEOK", "Duke Energy Ohio & Kentucky", 39.1, -84.5),
    z("PJM:DOM", "Dominion Energy Virginia", 37.6, -77.5),
    z("PJM:DPL", "Delmarva Power", 38.8, -75.5),
    z("PJM:DUQ", "Duquesne Light", 40.44, -80.0),
    z("PJM:EKPC", "East Kentucky Power Cooperative", 37.8, -84.3),
    z("PJM:JC", "Jersey Central Power & Light", 40.6, -74.5),
    z("PJM:ME", "Met-Ed (FirstEnergy)", 40.3, -76.0),
    z("PJM:PE", "PECO Energy", 40.0, -75.25),
    z("PJM:PEP", "Pepco", 38.95, -77.0),
    z("PJM:PL", "PPL Electric Utilities", 40.9, -76.2),
    z("PJM:PN", "Penelec (FirstEnergy)", 41.0, -78.5),
    z("PJM:PS", "Public Service Electric & Gas", 40.7, -74.2),
    z("PJM:RECO", "Rockland Electric", 41.1, -74.1),
    // Balancing authorities.
    z("PJM", "PJM Interconnection", 39.9, -78.5),
    z("ERCO", "ERCOT (Texas)", 31.0, -98.5),
    z("CISO", "California ISO", 36.8, -119.5),
    z("MISO", "Midcontinent ISO", 41.5, -90.0),
    z("NYIS", "New York ISO", 42.9, -75.5),
    z("ISNE", "ISO New England", 43.5, -71.5),
    z("SWPP", "Southwest Power Pool", 37.5, -98.5),
    z("SOCO", "Southern Company", 32.8, -85.8),
    z("TVA", "Tennessee Valley Authority", 35.8, -86.5),
    z("FPL", "Florida Power & Light", 27.0, -80.8),
    z("DUK", "Duke Energy Carolinas", 35.3, -80.8),
    z("BPAT", "Bonneville Power Administration", 46.0, -120.5),
    z("PACE", "PacifiCorp East", 41.5, -111.5),
    z("NEVP", "Nevada Power (NV Energy)", 36.2, -115.2),
    z("AZPS", "Arizona Public Service", 33.6, -112.1),
    z("PSCO", "Public Service Co. of Colorado (Xcel)", 39.7, -104.9),
];

/// A zone's years, oldest first.
pub fn years(code: &str) -> Vec<Year> {
    YEARS.iter().filter(|y| y.zone == code).copied().collect()
}

#[cfg(test)]
mod tests {
    /// Every zone with years has a place, and Dominion's grew while PECO's
    /// didn't.
    #[test]
    fn dominion_grew_peco_did_not() {
        for y in super::YEARS { assert!(super::ZONES.iter().any(|z| z.code == y.zone), "{}", y.zone) }
        let (dom, pe) = (super::years("PJM:DOM"), super::years("PJM:PE"));
        let at = |v: &[super::Year], y: i32| v.iter().find(|x| x.year == y).unwrap().mwh;
        assert!(at(&dom, 2025) > 1.25 * at(&dom, 2019));
        assert!((at(&pe, 2025) / at(&pe, 2019) - 1.0).abs() < 0.05);
    }
}

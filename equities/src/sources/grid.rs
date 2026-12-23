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

/// What a site on the grid is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteKind { Battery, DataCenter, Miner }

/// A place that draws on the grid or stores for it: where, whose, how
/// much (MW: a battery's or a site's capacity, or a data center's average
/// draw where that's what's reported; the source says which).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub name: &'static str,
    pub owner: &'static str,
    pub ticker: Option<&'static str>,
    pub kind: SiteKind,
    pub region: &'static str,
    pub country: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub mw: f64,
    pub mwh: Option<f64>,
    pub source: &'static str,
}

/// Sites read from companies' own reports. Places are the town's or the
/// county's, approximate.
pub static REPORTED_SITES: &[Site] = &[
    // IREN: its data centers (monthly updates to May 2025; 10-K for fiscal 2026).
    Site { name: "Childress", owner: "IREN", ticker: Some("IREN"), kind: SiteKind::Miner, region: "TX", country: "US", lat: 34.43, lon: -100.20, mw: 750.0, mwh: None, source: "IREN monthly update, May 2025 (operating and under construction)" },
    Site { name: "Sweetwater", owner: "IREN", ticker: Some("IREN"), kind: SiteKind::DataCenter, region: "TX", country: "US", lat: 32.47, lon: -100.41, mw: 2000.0, mwh: None, source: "IREN 10-K, fiscal 2026 (Sweetwater 1 and 2)" },
    Site { name: "Kiowa", owner: "IREN", ticker: Some("IREN"), kind: SiteKind::DataCenter, region: "OK", country: "US", lat: 34.72, lon: -98.98, mw: 1600.0, mwh: None, source: "IREN 10-K, fiscal 2026" },
    Site { name: "Mackenzie", owner: "IREN", ticker: Some("IREN"), kind: SiteKind::Miner, region: "BC", country: "CA", lat: 55.34, lon: -123.09, mw: 80.0, mwh: None, source: "IREN monthly update" },
    Site { name: "Prince George", owner: "IREN", ticker: Some("IREN"), kind: SiteKind::DataCenter, region: "BC", country: "CA", lat: 53.92, lon: -122.75, mw: 50.0, mwh: None, source: "IREN monthly update" },
    Site { name: "Canal Flats", owner: "IREN", ticker: Some("IREN"), kind: SiteKind::Miner, region: "BC", country: "CA", lat: 50.15, lon: -115.81, mw: 30.0, mwh: None, source: "IREN monthly update" },
    // Microsoft: its largest data centers' fiscal 2025 electricity (MWh), and
    // the average draw that is (MW).
    Site { name: "Boydton", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "VA", country: "US", lat: 36.67, lon: -78.39, mw: 3_113_847.0 / 8760.0, mwh: Some(3_113_847.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
    Site { name: "Cheyenne", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "WY", country: "US", lat: 41.14, lon: -104.82, mw: 1_091_460.0 / 8760.0, mwh: Some(1_091_460.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
    Site { name: "Ashburn", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "VA", country: "US", lat: 39.04, lon: -77.49, mw: 828_925.0 / 8760.0, mwh: Some(828_925.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
    Site { name: "Dublin", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "", country: "IE", lat: 53.35, lon: -6.26, mw: 1_308_581.0 / 8760.0, mwh: Some(1_308_581.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
    Site { name: "Hollands Kroon", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "", country: "NL", lat: 52.88, lon: 4.98, mw: 1_291_170.0 / 8760.0, mwh: Some(1_291_170.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
    Site { name: "Gävle – Sandviken", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "", country: "SE", lat: 60.67, lon: 17.14, mw: 704_549.0 / 8760.0, mwh: Some(704_549.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
    Site { name: "Singapore", owner: "Microsoft", ticker: Some("MSFT"), kind: SiteKind::DataCenter, region: "", country: "SG", lat: 1.35, lon: 103.82, mw: 338_845.0 / 8760.0, mwh: Some(338_845.0), source: "2026 Microsoft Environmental Data Fact Sheet, table 15: fiscal 2025, average draw" },
];

/// A battery plant's supplier, as public reporting names it (the EIA's
/// inventory names owners, not vendors). `plant`: the start of its EIA
/// plant name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vendor {
    pub plant: &'static str,
    pub vendor: &'static str,
    pub source: &'static str,
}

/// Every supplier found, with where it was reported.
pub static BATTERY_VENDORS: &[Vendor] = &[
    Vendor { plant: "Menifee Power Bank", vendor: "BYD", source: "Calpine, Nova Power Bank fact sheet (2024); Canary Media" },
    Vendor { plant: "McGrau Ford", vendor: "Tesla (Megapack 2XL)", source: "Energy-Storage.news: Georgia Power's Tesla supply agreement (2024)" },
    Vendor { plant: "Green River Energy Center", vendor: "Tesla (484 Megapacks)", source: "Electrek, June 2026: online, PacifiCorp's PPA" },
];

/// A battery plant's supplier, where one has been found: the ones read
/// here first, then the tesla-megapack-tracker's (by the EIA's plant name
/// exactly).
pub fn battery_vendor(plant: &str) -> Option<&'static Vendor> {
    BATTERY_VENDORS.iter().find(|v| plant.starts_with(v.plant))
        .or_else(|| super::grid_sites_eia::TRACKED_VENDORS.iter().find(|v| v.plant == plant))
}

/// Every site: the reported ones, then the EIA's largest batteries.
pub fn sites() -> Vec<Site> {
    REPORTED_SITES.iter().chain(super::grid_sites_eia::BATTERIES).copied().collect()
}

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

#[cfg(test)]
mod vendor_tests {
    /// Every supplier found names a plant among the sites.
    #[test]
    fn vendors_name_sites() {
        let sites = super::sites();
        for v in super::BATTERY_VENDORS {
            assert!(sites.iter().any(|s| s.name.starts_with(v.plant)), "{}", v.plant);
        }
    }

    /// The tracker's suppliers name plants exactly, and agree with the
    /// ones read here where both name one (the maker's first word).
    #[test]
    fn tracker_agrees() {
        let sites = super::sites();
        let first = |s: &str| s.split_whitespace().next().unwrap_or("").to_string();
        for t in super::super::grid_sites_eia::TRACKED_VENDORS {
            assert!(sites.iter().any(|s| s.name == t.plant), "{}", t.plant);
            if let Some(h) = super::BATTERY_VENDORS.iter().find(|h| t.plant.starts_with(h.plant)) {
                assert_eq!(first(h.vendor), first(t.vendor), "{}", t.plant);
            }
        }
        assert_eq!(super::battery_vendor("Dynegy Moss Landing Power Plant Hybrid").map(|v| v.vendor), Some("LG"));
        assert!(super::battery_vendor("Kapolei Energy Storage").unwrap().vendor.starts_with("Tesla"));
    }
}

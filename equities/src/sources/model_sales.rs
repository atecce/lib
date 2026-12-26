//! Units by nameplate, brand, powertrain or region as the makers state
//! them, read by perl/model_sales_rs.pl into model_sales_filed.rs:
//!
//! - Ford: its quarterly US sales releases (8-K), nameplate by nameplate
//!   (src/nameplates.txt), sentence by sentence
//! - Tesla: its production and deliveries table (8-K), Model 3/Y and other
//!   models, worldwide
//! - GM: its U.S. deliveries table by model, a PDF on its newsroom; a row's
//!   `filed` is the first of the month after its quarter (its release
//!   comes in the first days), its accession the PDF's name
//! - Toyota: its results presentation's retail sales (6-K), Toyota and
//!   Lexus by powertrain (HEV, PHEV, BEV, FCEV) and the group's total,
//!   worldwide, in thousands; its fiscal year starts in April
//! - Honda: its automobile business's unit sales by region (6-K), Honda
//!   Group's (with its equity-method affiliates) and consolidated, in
//!   thousands; its fiscal year starts in April
//! - Stellantis: its interim reports' consolidated shipments by region
//!   (6-K), in thousands, Maserati a brand of its own
//! - Ferrari: its results' shipments by region (6-K), units
//! - VinFast: its operating highlights (6-K), EVs and e-scooters delivered
//! - Rivian, Lucid: vehicles produced and delivered (8-K), each quarter
//! - Polestar: cars delivered, then retail sales (6-K), each quarter, often
//!   "approximately" or "an estimated" (the words kept)
//!
//! Thousands are written out in units (a stated 1,402 thousand is
//! 1,402,000). Honda's, Toyota's and others' tables restate the year
//! before; the latest filing's figure stands in `quarterly`.

use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sold {
    pub ticker: &'static str,
    pub filed: NaiveDate,
    pub accession: &'static str,
    /// The calendar quarter the period ends in (its scope says how much
    /// of it, and of the year, it covers).
    pub year: i32,
    pub quarter: u32,
    /// A model, a brand ("Maserati"), a powertrain ("BEV") or the whole
    /// ("Vehicles", "Cars", "Automobiles (consolidated)").
    pub nameplate: &'static str,
    /// sold, retail sold, delivered, shipped or produced.
    pub measure: &'static str,
    /// quarter, year to date, year, fiscal year to date, fiscal year,
    /// month, or unstated.
    pub scope: &'static str,
    /// Where: "US" (Ford's and GM's releases), "global" (the maker's
    /// whole), or a region as the maker names it ("North America",
    /// "EMEA", "Enlarged Europe").
    pub region: &'static str,
    pub units: u64,
    pub said: &'static str,
}

pub use super::model_sales_filed::SOLD;

/// A maker's statements, oldest first.
pub fn by(ticker: &str) -> Vec<Sold> { SOLD.iter().filter(|s| s.ticker.eq_ignore_ascii_case(ticker)).copied().collect() }

/// The region that's a maker's whole as its rows state it: the US for
/// Ford's and GM's releases, the world for the rest.
pub fn whole(ticker: &str) -> &'static str { if matches!(ticker, "F" | "GM") { "US" } else { "global" } }

/// A nameplate's units over each quarter, the maker's whole (`whole`),
/// where a filing states the quarter's alone: (year, quarter, units),
/// oldest first, the latest filing's figure for a quarter.
pub fn quarterly(ticker: &str, nameplate: &str, measure: &str) -> Vec<(i32, u32, u64)> {
    quarterly_in(ticker, nameplate, measure, whole(ticker))
}

/// Likewise in a region.
pub fn quarterly_in(ticker: &str, nameplate: &str, measure: &str, region: &str) -> Vec<(i32, u32, u64)> {
    let mut v: Vec<Sold> = by(ticker).into_iter().filter(|s| s.nameplate == nameplate && s.measure == measure && s.scope == "quarter" && s.region == region).collect();
    v.sort_by_key(|s| (s.year, s.quarter, s.filed));
    let mut out: Vec<(i32, u32, u64)> = Vec::new();
    for s in v {
        match out.last_mut() { Some(l) if (l.0, l.1) == (s.year, s.quarter) => l.2 = s.units, _ => out.push((s.year, s.quarter, s.units)) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stated(ticker: &str, year: i32, quarter: u32, nameplate: &str, measure: &str, scope: &str, region: &str) -> Vec<u64> {
        by(ticker).into_iter().filter(|s| (s.year, s.quarter, s.nameplate, s.measure, s.scope, s.region) == (year, quarter, nameplate, measure, scope, region)).map(|s| s.units).collect()
    }

    /// Tesla's table: Model 3/Y deliveries every quarter, far above its
    /// other models'.
    #[test]
    fn tesla_by_model() {
        let y = quarterly("TSLA", "Model 3/Y", "delivered");
        let other = quarterly("TSLA", "Other models", "delivered");
        assert!(y.len() >= 8, "{y:?}");
        let last = y.last().unwrap();
        let o = other.iter().find(|x| (x.0, x.1) == (last.0, last.1)).unwrap();
        assert!(last.2 > 10 * o.2);
    }

    /// GM's tables, quarter by quarter: the Equinox's 54,185 in the first
    /// quarter of 2024 and 71,002 in 2025's (each table restating the year
    /// before's); the light-duty Silverado's 84,586 and 78,199.
    #[test]
    fn gm_quarters() {
        let eq = quarterly("GM", "Equinox", "delivered");
        assert!(eq.contains(&(2024, 1, 54_185)) && eq.contains(&(2025, 1, 71_002)), "{eq:?}");
        let ld = quarterly("GM", "Silverado LD", "delivered");
        assert!(ld.contains(&(2024, 1, 84_586)) && ld.contains(&(2025, 1, 78_199)), "{ld:?}");
        assert!(eq.len() >= 8, "a quarter a table and the year before's: {eq:?}");
    }

    /// Ford's releases: a nameplate and its count, the scope read.
    #[test]
    fn ford_by_nameplate() {
        let f = by("F");
        assert!(f.iter().any(|s| s.nameplate == "Transit" && s.units == 152_738 && s.scope == "year" && s.region == "US"), "{:?}", f.iter().filter(|s| s.nameplate == "Transit").collect::<Vec<_>>());
        assert!(f.iter().any(|s| s.nameplate == "F-150 Lightning" && s.units == 7_743));
        assert!(f.iter().map(|s| s.nameplate).collect::<std::collections::BTreeSet<_>>().len() >= 12);
    }

    /// Toyota's first half of fiscal 2027 (to September 2026): 231 thousand
    /// battery-electric Toyotas and Lexuses at retail, 101 thousand a year
    /// before; 5,381 thousand retail in all.
    #[test]
    fn toyota_by_powertrain() {
        assert!(stated("TM", 2026, 3, "BEV", "retail sold", "fiscal year to date", "global").contains(&231_000));
        assert!(stated("TM", 2025, 3, "BEV", "retail sold", "fiscal year to date", "global").contains(&101_000));
        assert!(stated("TM", 2026, 3, "Total retail (Toyota group)", "retail sold", "fiscal year to date", "global").contains(&5_381_000));
    }

    /// Honda's six months to September 2026: 897 thousand automobiles in
    /// North America; 1,404 thousand consolidated, 1,569 thousand with its
    /// affiliates.
    #[test]
    fn honda_by_region() {
        assert!(stated("HMC", 2026, 3, "Automobiles (Honda Group)", "sold", "fiscal year to date", "North America").contains(&897_000));
        assert!(stated("HMC", 2026, 3, "Automobiles (consolidated)", "sold", "fiscal year to date", "global").contains(&1_404_000));
        assert!(stated("HMC", 2026, 3, "Automobiles (Honda Group)", "sold", "fiscal year to date", "global").contains(&1_569_000));
    }

    /// Stellantis's third quarter of 2026: 357 thousand shipped in North
    /// America, 1,286 thousand in all.
    #[test]
    fn stellantis_by_region() {
        assert_eq!(quarterly_in("STLA", "Vehicles", "shipped", "North America").iter().find(|x| (x.0, x.1) == (2026, 3)).map(|x| x.2), Some(357_000));
        assert_eq!(quarterly("STLA", "Vehicles", "shipped").iter().find(|x| (x.0, x.1) == (2026, 3)).map(|x| x.2), Some(1_286_000));
    }

    /// Ferrari's third quarter of 2026: 1,487 cars to EMEA; 10,170 in the
    /// nine months; the quarters add up to the half.
    #[test]
    fn ferrari_by_region() {
        assert_eq!(quarterly_in("RACE", "Cars", "shipped", "EMEA").iter().find(|x| (x.0, x.1) == (2026, 3)).map(|x| x.2), Some(1_487));
        assert!(stated("RACE", 2026, 3, "Cars", "shipped", "year to date", "global").contains(&10_170));
        let q = quarterly("RACE", "Cars", "shipped");
        let get = |y, n| q.iter().find(|x| (x.0, x.1) == (y, n)).unwrap().2;
        assert!(stated("RACE", 2026, 2, "Cars", "shipped", "year to date", "global").contains(&(get(2026, 1) + get(2026, 2))));
    }

    /// VinFast's third quarter of 2026: 82,580 EVs delivered.
    #[test]
    fn vinfast_deliveries() {
        assert_eq!(quarterly("VFS", "EVs", "delivered").iter().find(|x| (x.0, x.1) == (2026, 3)).map(|x| x.2), Some(82_580));
    }

    /// Rivian's first quarter of 2024: 13,980 produced, 13,588 delivered;
    /// Lucid's fourth of 2025: 8,412 produced, 5,345 delivered.
    #[test]
    fn rivian_and_lucid() {
        let at = |t, m, y, q| quarterly(t, "Vehicles", m).iter().find(|x| (x.0, x.1) == (y, q)).map(|x| x.2);
        assert_eq!(at("RIVN", "produced", 2024, 1), Some(13_980));
        assert_eq!(at("RIVN", "delivered", 2024, 1), Some(13_588));
        assert_eq!(at("LCID", "produced", 2025, 4), Some(8_412));
        assert_eq!(at("LCID", "delivered", 2025, 4), Some(5_345));
        assert!(quarterly("RIVN", "Vehicles", "delivered").len() >= 12);
    }

    /// Polestar's first quarter of 2026: 13,126 cars at retail.
    #[test]
    fn polestar_retail() {
        assert_eq!(quarterly("PSNY", "Cars", "retail sold").iter().find(|x| (x.0, x.1) == (2026, 1)).map(|x| x.2), Some(13_126));
    }
}

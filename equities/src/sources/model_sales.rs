//! Units by nameplate as the makers state them (Ford's quarterly US sales
//! releases and Tesla's production and deliveries table, filed as 8-Ks;
//! GM's U.S. deliveries table, a PDF on its newsroom), read by
//! perl/model_sales_rs.pl into model_sales_filed.rs. Ford's nameplates are
//! src/nameplates.txt's; GM's and Tesla's as their tables write them. A
//! GM row's `filed` is the first of the month after its quarter (its
//! release comes in the first days), its accession the PDF's name.

use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sold {
    pub ticker: &'static str,
    pub filed: NaiveDate,
    pub accession: &'static str,
    /// The quarter the filing reports (its scope says how much of it).
    pub year: i32,
    pub quarter: u32,
    pub nameplate: &'static str,
    /// sold, delivered or produced.
    pub measure: &'static str,
    /// quarter, year to date, year, month, or unstated.
    pub scope: &'static str,
    pub units: u64,
    pub said: &'static str,
}

pub use super::model_sales_filed::SOLD;

/// A maker's statements, oldest first.
pub fn by(ticker: &str) -> Vec<Sold> { SOLD.iter().filter(|s| s.ticker.eq_ignore_ascii_case(ticker)).copied().collect() }

/// A nameplate's units over each quarter, where a filing states the
/// quarter's alone: (year, quarter, units), oldest first, the latest
/// filing's figure for a quarter.
pub fn quarterly(ticker: &str, nameplate: &str, measure: &str) -> Vec<(i32, u32, u64)> {
    let mut v: Vec<Sold> = by(ticker).into_iter().filter(|s| s.nameplate == nameplate && s.measure == measure && s.scope == "quarter").collect();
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

    /// Ford's releases: a nameplate and its count, the scope read.
    #[test]
    fn ford_by_nameplate() {
        let f = by("F");
        assert!(f.iter().any(|s| s.nameplate == "Transit" && s.units == 152_738 && s.scope == "year"), "{:?}", f.iter().filter(|s| s.nameplate == "Transit").collect::<Vec<_>>());
        assert!(f.iter().any(|s| s.nameplate == "F-150 Lightning" && s.units == 7_743));
        assert!(f.iter().map(|s| s.nameplate).collect::<std::collections::BTreeSet<_>>().len() >= 12);
    }
}

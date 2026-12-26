//! Total revenue as each company files it in its XBRL facts
//! (perl/revenue_rs.pl into revenue_filed.rs): for each fiscal year and
//! quarter, the largest of Revenues, RevenueFromContractWithCustomer*,
//! SalesRevenueNet (us-gaap) or Revenue (ifrs-full) it files, USD only.
//! The source of `companies::revenue` where a company's statements in lib
//! carry no revenue for a period.
//!
//! Regenerated with the companies whose power lib knows:
//!
//! ```text
//! EDGAR_CONTACT='Name email' perl/facts_universe.sh   # every company in src/universe.txt
//! ```
//!
//! Where the company facts lag a filing, the company's module adds what
//! its filed instance states (Digital Realty's 2026 10-Qs: companies::dlr).

use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Revenue {
    pub ticker: &'static str,
    pub start: NaiveDate,
    pub end: NaiveDate,
    /// 12 (a fiscal year) or 3 (a quarter).
    pub months: u32,
    pub usd: f64,
    /// The element it was read from.
    pub element: &'static str,
    pub accession: &'static str,
    pub filed: NaiveDate,
}

pub use super::revenue_filed::REVENUE;

/// A company's rows, oldest first.
pub fn by(ticker: &str) -> Vec<Revenue> {
    let mut v: Vec<Revenue> = REVENUE.iter().filter(|r| r.ticker.eq_ignore_ascii_case(ticker)).copied().collect();
    v.sort_by_key(|r| (r.end, r.months));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    /// Equinix's 2025, $9,217m, filed under the contract-revenue element;
    /// Digital Realty's 2025, $6,112.692m, under Revenues (a REIT's, with
    /// its rent); Meta's, Texas Instruments' and GlobalFoundries' (IFRS)
    /// totals present for 2025.
    #[test]
    fn totals() {
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd).unwrap();
        let year = |t: &str| by(t).into_iter().find(|r| r.months == 12 && r.end == d(2025, 12, 31)).unwrap();
        assert_eq!(year("EQIX").usd, 9_217_000_000.0);
        assert_eq!((year("DLR").usd, year("DLR").element), (6_112_692_000.0, "us-gaap:Revenues"));
        for t in ["META", "TXN", "GFS"] {
            assert!(by(t).iter().any(|r| r.months == 12 && r.end.year() == 2025), "{t}");
        }
    }
}

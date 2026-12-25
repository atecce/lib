//! Digital Realty's revenue where EDGAR's company facts lag its filings:
//! its 10-Qs for the second and third quarters of 2026 are filed in XBRL
//! (us-gaap:Revenues, under its own CIK 1297996) but absent from its
//! companyfacts.json, which ends with the first quarter's. Read from the
//! filed instances (perl/instance_facts.pl us-gaap:Revenues
//! dlr-20260630x10q_htm.xml dlr-20260930x10q_htm.xml), the entity's whole
//! (no dimensions):
//!
//! - 0001104659-26-089296 (filed 31 July 2026): Q2 2026 $1,924.040m; six
//!   months $3,559.213m, Q1's $1,635.173m (company facts) and Q2's.
//! - 0001104659-26-120710 (filed 30 October 2026): Q3 2026 $1,902.418m;
//!   nine months 2026 $5,461.631m, 2025 $4,478.021m.
//!
//! The fourth quarter of 2025 isn't tagged on its own: the year's
//! $6,112.692m (10-K, company facts) less the nine months' $4,478.021m,
//! $1,634.671m.

use chrono::NaiveDate;
use crate::Period;

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

/// The quarters the company facts lack: (end, period, revenue).
pub fn rows() -> Vec<(NaiveDate, Period, f64)> {
    vec![
        (d(2025, 12, 31), Period::ThreeMonths, 6_112_692_000.0 - 4_478_021_000.0),
        (d(2026, 6, 30), Period::ThreeMonths, 1_924_040_000.0),
        (d(2026, 9, 30), Period::ThreeMonths, 1_902_418_000.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The quarters add to the filed six and nine months: Q1 (company
    /// facts) + Q2 = $3,559.213m; + Q3 = $5,461.631m.
    #[test]
    fn quarters_add_to_the_filed_totals() {
        let q = |end| rows().into_iter().find(|r| r.0 == end).unwrap().2;
        let q1 = 1_635_173_000.0;
        assert!((q1 + q(d(2026, 6, 30)) - 3_559_213_000.0).abs() < 1.0);
        assert!((q1 + q(d(2026, 6, 30)) + q(d(2026, 9, 30)) - 5_461_631_000.0).abs() < 1.0);
        assert!((q(d(2025, 12, 31)) - 1_634_671_000.0).abs() < 1.0);
    }
}

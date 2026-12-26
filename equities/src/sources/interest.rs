//! Gross interest expense as each company files it in its XBRL facts
//! (perl/interest_rs.pl into interest_filed.rs): the first of
//! InterestExpense, InterestExpenseNonoperating, InterestExpenseDebt,
//! InterestAndDebtExpense (us-gaap) or FinanceCosts (ifrs-full) it files
//! for a period, fiscal years and quarters, USD only. The source of
//! `companies::interest_expense` where a company's statements in lib carry
//! no interest line.
//!
//! Regenerated for every company lib knows:
//!
//! ```text
//! EDGAR_CONTACT='Name email' perl/facts_universe.sh   # every company in src/universe.txt
//! ```
//!
//! Left out, and why (no gross figure lib can read):
//! - TSM: files in TWD (its FinanceCosts in USD are a convenience
//!   translation of some years only).
//! - CORZ: files only a net interest line (income against expense).
//! - RIOT: InterestExpense ends with 2021; later years file only cash paid.
//! - CRWV: its interest note is read by its own module (crwv).

use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interest {
    pub ticker: &'static str,
    pub start: NaiveDate,
    pub end: NaiveDate,
    /// 12 (a fiscal year) or 3 (a quarter).
    pub months: u32,
    pub usd: f64,
    /// The element it was read from ("us-gaap:InterestExpenseNonoperating").
    pub element: &'static str,
    pub accession: &'static str,
    pub filed: NaiveDate,
}

pub use super::interest_filed::INTEREST;

/// A company's rows, oldest first.
pub fn by(ticker: &str) -> Vec<Interest> {
    let mut v: Vec<Interest> = INTEREST.iter().filter(|r| r.ticker.eq_ignore_ascii_case(ticker)).copied().collect();
    v.sort_by_key(|r| (r.end, r.months));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year(ticker: &str, end: NaiveDate) -> Option<Interest> { by(ticker).into_iter().find(|r| r.months == 12 && r.end == end) }

    /// Figures checked against the companies' filed facts: Alphabet's 2025
    /// interest expense $736m (InterestExpenseNonoperating), Microsoft's
    /// fiscal 2026 $3,051m, Digital Realty's 2025 $437.947m (InterestExpense),
    /// Texas Instruments' 2025 $543m (InterestAndDebtExpense),
    /// GlobalFoundries' 2025 $93m (IFRS FinanceCosts).
    #[test]
    fn filed_figures() {
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd).unwrap();
        let g = year("GOOGL", d(2025, 12, 31)).unwrap();
        assert_eq!((g.usd, g.element), (736e6, "us-gaap:InterestExpenseNonoperating"));
        assert_eq!(year("MSFT", d(2026, 6, 30)).unwrap().usd, 3_051e6);
        assert_eq!(year("DLR", d(2025, 12, 31)).unwrap().usd, 437_947_000.0);
        let t = year("TXN", d(2025, 12, 31)).unwrap();
        assert_eq!((t.usd, t.element), (543e6, "us-gaap:InterestAndDebtExpense"));
        assert_eq!(year("GFS", d(2025, 12, 31)).unwrap().element, "ifrs-full:FinanceCosts");
    }

    /// The element of an earlier taxonomy wins where both are filed for
    /// the same period, and cash paid is never read.
    #[test]
    fn elements() {
        assert!(INTEREST.iter().all(|r| !r.element.contains("Paid") && !r.element.contains("Incurred")));
        // Taiwan Semiconductor files in TWD; its 20-Fs tag a USD convenience
        // translation for some years (finance costs). Core Scientific's net line is
        // never read; since its 2026 10-Qs it also tags gross
        // InterestExpenseDebt, which is.
        assert!(by("TSM").iter().all(|r| r.element == "ifrs-full:FinanceCosts"));
        assert!(by("CORZ").iter().all(|r| r.element == "us-gaap:InterestExpenseDebt"));
    }
}

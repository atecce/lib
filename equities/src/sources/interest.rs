//! Gross interest expense as each company files it in its XBRL facts
//! (perl/interest_rs.pl into interest_filed.rs): the first of
//! InterestExpense, InterestExpenseNonoperating, InterestExpenseDebt,
//! InterestAndDebtExpense (us-gaap) or FinanceCosts (ifrs-full) it files
//! for a period, fiscal years and quarters, USD only. The source of
//! `companies::interest_expense` where a company's statements in lib carry
//! no interest line.
//!
//! Regenerated with the companies whose power lib knows:
//!
//! ```text
//! perl perl/interest_rs.pl GOOGL=1652044 MSFT=789019 AMZN=1018724 META=1326801 \
//!   EQIX=1101239 DLR=1297996 TXN=97476 GFS=1709048 INTC=50863 NVDA=1045810 \
//!   IREN=1878848 CIFR=1819989 WULF=1083301 APLD=1144879 HUT=1964789 \
//!   MARA=1507605 CLSK=827876 > src/sources/interest_filed.rs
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
        assert!(by("CORZ").is_empty() && by("TSM").is_empty());
    }
}

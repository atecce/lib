//! Remaining performance obligations, the backlog: revenue contracted and
//! not yet recognized, as each company files it (us-gaap
//! RevenueRemainingPerformanceObligation), and the customers it names in
//! it. The clouds' leading line: what's sold and not yet built, or not yet
//! powered. Company-wide as filed: Amazon's "primarily related to AWS",
//! Alphabet's mostly Google Cloud's, Microsoft's its commercial business's
//! (Microsoft 365 with Azure), Oracle's all of its own.
//!
//! The figures: backlog_filed.rs (perl/backlog_rs.pl, from EDGAR's
//! company-concept API and the filings' inline XBRL).

use chrono::NaiveDate;

/// A company's backlog at a period's end, as the latest filing for it
/// stated it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backlog {
    pub ticker: &'static str,
    pub end: NaiveDate,
    pub usd: f64,
    pub form: &'static str,
    pub filed: NaiveDate,
}

/// A named customer's share of a company's backlog (srt:MajorCustomersAxis).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomerBacklog {
    pub ticker: &'static str,
    pub end: NaiveDate,
    pub customer: &'static str,
    pub usd: f64,
    pub form: &'static str,
    pub filed: NaiveDate,
}

pub use super::backlog_filed::{CUSTOMERS, FILED};

/// `ticker`'s backlog, oldest first.
pub fn of(ticker: &str) -> Vec<Backlog> {
    FILED.iter().filter(|b| b.ticker.eq_ignore_ascii_case(ticker)).copied().collect()
}

/// The customers `ticker` names in its backlog, oldest first.
pub fn customers(ticker: &str) -> Vec<CustomerBacklog> {
    CUSTOMERS.iter().filter(|b| b.ticker.eq_ignore_ascii_case(ticker)).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }
    fn bn(t: &str, d: NaiveDate) -> Option<f64> { of(t).iter().find(|b| b.end == d).map(|b| (b.usd / 1e9).round()) }

    /// As filed: Amazon's from its inline XBRL ($578bn), the others' from
    /// the concept API; each company's ends in order; Amazon names OpenAI.
    #[test]
    fn the_providers_backlogs() {
        assert_eq!(bn("AMZN", day(2026, 9, 30)), Some(578.0));
        assert_eq!(bn("ORCL", day(2026, 11, 30)), Some(638.0));
        assert_eq!(bn("GOOGL", day(2026, 9, 30)), Some(568.0));
        for t in ["ORCL", "MSFT", "AMZN", "GOOGL", "CRWV"] {
            let b = of(t);
            assert!(b.len() >= 5, "{t}");
            assert!(b.windows(2).all(|w| w[0].end < w[1].end), "{t}");
        }
        assert!(customers("AMZN").iter().any(|c| c.customer.starts_with("Open AI") && (c.usd / 1e9).round() == 38.0));
    }
}

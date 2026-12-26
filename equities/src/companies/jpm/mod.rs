//! JPMorgan Chase & Co.: the bank Aaron Burr's Manhattan Company (1799)
//! became, through Chase Manhattan (1955), Chemical (1996) and J.P. Morgan
//! (2000). Its filings' statements, as filed, synthesized from their text
//! and typed (statements.rs).

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(19617)];
/// It lends and invests its depositors' money.
pub const BUSINESS: crate::company::Business = crate::company::Business::AssetManager;

/// Its statements, typed: its revenue and its assets by kind.
pub mod statements;
/// The statements' structs, generated from their specs (filed.rs).
pub use filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, synthesized from the
/// filings' text (perl/literals.pl and this module's specs).
pub mod filed;

/// Its bank's (JPMorgan Chase Bank, N.A.: FDIC certificate 628, Chase
/// Manhattan Bank's before 2001) deposits each quarter from 1984, from its
/// Call Reports (crate::banking, among the largest banks'): what of them
/// the money stock counts.
pub use crate::banking::cert_628 as call_reports;

/// Its bank's FDIC certificate.
pub const FDIC_CERTIFICATE: u32 = 628;

#[cfg(test)]
mod tests {
    use super::call_reports::deposits;
    use crate::breakdown::gaps;

    /// Its bank's deposits, every quarter from 1984: the Call Report's
    /// identities hold (offices to the total; checking, savings and time to
    /// the domestic; time deposits' sizes to theirs); what the money stock
    /// counts and leaves out adds to the total; M2 counts more than M1, and
    /// both are some of its deposits.
    #[test]
    fn its_deposits_add_up() {
        let all = deposits();
        assert!(all.len() >= 171, "{}", all.len());
        let found = crate::banking::gaps(all);
        assert!(found.is_empty(), "{}", found.join("\n"));
        let found = gaps(all, 1000.0);
        assert!(found.is_empty(), "{}", found.join("\n"));
        for d in all {
            let (Some(m1), Some(m2)) = (d.m1(), d.m2()) else { continue };
            assert!(0.0 < m1 && m1 <= m2 && m2 < d.total, "{}: M1 {m1}, M2 {m2}, of {}", d.date, d.total);
            assert!(d.m2_time() >= 0.0, "{}: small time {} less retirement {}", d.date, d.time_small, d.ira_and_keogh);
        }
        for w in all.windows(2) {
            let days = (w[1].date - w[0].date).num_days();
            assert!((89..=92).contains(&days), "{} then {}", w[0].date, w[1].date);
        }
    }
}

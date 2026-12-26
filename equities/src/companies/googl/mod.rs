//! Alphabet Inc.: Google's search, YouTube and their advertising,
//! subscriptions and devices, Google Cloud (its platform and Workspace),
//! and Other Bets (Waymo among them). Holding company of Google since
//! October 2015. Its filings' statements, as filed, read by their XBRL
//! elements (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1652044)];
/// Its tickers: class A, and class C (the registry's: build/companies.rs).
pub const TICKERS: &[&str] = &["GOOGL", "GOOG"];
/// It makes and sells its own products and services.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements};

    /// Its statements read, every one; and wherever a balance sheet files
    /// both, its assets are its liabilities and equity (to the million).
    #[test]
    fn its_statements_read_and_balance() {
        assert!(!income_statements().is_empty() && !cash_flow_statements().is_empty());
        let sheets = balance_sheets();
        assert!(!sheets.is_empty());
        for s in sheets {
            let (a, l): (Option<f64>, Option<f64>) = (s.total_assets.into(), s.liabilities_and_stockholders_equity.into());
            if let (Some(a), Some(l)) = (a, l) { assert!((a - l).abs() <= 1_000_000.0, "{}: {a} against {l}", s.date) }
        }
    }
}

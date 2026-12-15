//! JPMorgan Chase & Co.: the bank Aaron Burr's Manhattan Company (1799)
//! became, through Chase Manhattan (1955), Chemical (1996) and J.P. Morgan
//! (2000). Its filings' statements, as filed, synthesized from their text:
//! its income statement and balance sheet typed (statements.rs), its cash
//! flows a schedule (crate::schedule) until they are.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(19617)];
/// It lends and invests its depositors' money.
pub const BUSINESS: crate::company::Business = crate::company::Business::AssetManager;

/// Its statements, typed: its revenue and its assets by kind.
pub mod statements;
pub use statements::{BalanceSheet, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, synthesized from the
/// filings' text (perl/literals.pl and this module's specs).
pub mod filed;

//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { self.p }
}

/// Its segments' revenue (and, in later filings, their costs and income
/// on the same page), and their operating income.
pub use super::filed::{SegmentOperatingIncome, SegmentRevenue};

impl crate::Statement for SegmentRevenue {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for SegmentOperatingIncome {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { self.p }
}

/// Its revenue by product and service (Azure and Microsoft 365 cloud in
/// dollars since September 2026), and each filing's year before, recast.
pub use super::filed::{RevenueByOffering, RevenueByOfferingPrior};

impl crate::Statement for RevenueByOffering {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for RevenueByOfferingPrior {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("MSFT") }
    fn period(&self) -> Period { self.p }
}

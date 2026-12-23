//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GOOGL") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GOOGL") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GOOGL") }
    fn period(&self) -> Period { self.p }
}

/// Its segments (Google Services, Google Cloud, Other Bets): revenue,
/// operating income, and capital expenditures.
pub use super::filed::{CapexBySegment, SegmentOperatingIncome, SegmentRevenue};

impl crate::Statement for SegmentRevenue {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GOOGL") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for SegmentOperatingIncome {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GOOGL") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for CapexBySegment {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GOOGL") }
    fn period(&self) -> Period { self.p }
}

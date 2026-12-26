//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("AMZN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("AMZN") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("AMZN") }
    fn period(&self) -> Period { self.p }
}

/// Its segments (North America, International, AWS): net sales,
/// operating expenses and income; and the property each added.
pub use super::filed::{PropertyAdditionsBySegment, Segments};

impl crate::Statement for Segments {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("AMZN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for PropertyAdditionsBySegment {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("AMZN") }
    fn period(&self) -> Period { self.p }
}

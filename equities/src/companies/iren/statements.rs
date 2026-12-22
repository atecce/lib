//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("IREN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("IREN") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("IREN") }
    fn period(&self) -> Period { self.p }
}

/// Its costs by nature (electricity, employee benefits, the rest), each
/// segment's: cost of revenue, and overhead.
pub use super::filed::{CostOfRevenueByNature, SgaByNature};

impl crate::Statement for CostOfRevenueByNature {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("IREN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for SgaByNature {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("IREN") }
    fn period(&self) -> Period { self.p }
}

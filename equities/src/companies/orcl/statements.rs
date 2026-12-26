//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ORCL") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ORCL") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ORCL") }
    fn period(&self) -> Period { self.p }
}

/// Its segments (cloud and license; hardware; services): revenue,
/// direct expenses, margin.
pub use super::filed::Segments;

impl crate::Statement for Segments {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ORCL") }
    fn period(&self) -> Period { self.p }
}

/// Its revenue by offering: cloud applications and cloud infrastructure
/// (OCI), software license and support; by ecosystem before fiscal 2026.
pub use super::filed::RevenuesByOffering;

impl crate::Statement for RevenuesByOffering {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ORCL") }
    fn period(&self) -> Period { self.p }
}

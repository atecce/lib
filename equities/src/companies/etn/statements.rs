//! Eaton's statements as it presents them, each line as filed, in dollars,
//! from its 10-Q for the quarter to June 30, 2015, the first whose report
//! pages the reader reads: their structs and each filing's generated
//! together, by element (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ETN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ETN") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("ETN") }
    fn period(&self) -> Period { self.p }
}

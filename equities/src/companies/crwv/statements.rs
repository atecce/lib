//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CRWV") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CRWV") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CRWV") }
    fn period(&self) -> Period { self.p }
}

/// Its debt facility by facility (the Debt note's schedule), at each
/// period's end.
pub use super::filed::Debt;

impl crate::Statement for Debt {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CRWV") }
    fn period(&self) -> Period { Period::PointInTime }
}

/// Its interest on debt: paid, in kind, capitalized, and the amortization
/// of its financing costs.
pub use super::filed::InterestExpense;

impl crate::Statement for InterestExpense {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CRWV") }
    fn period(&self) -> Period { self.p }
}

/// Its largest customers' shares of its revenue, as fractions: customers
/// A, B and C as it names them (it doesn't say who).
pub use super::filed::CustomerConcentration;

impl crate::Statement for CustomerConcentration {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CRWV") }
    fn period(&self) -> Period { self.p }
}

/// Its interest expense on debt as (period end, period, dollars): the
/// interest note's total (after capitalized interest), for
/// characteristics' interest a megawatt-hour (companies::interest_expense).
pub fn interest_expense_rows() -> Vec<(chrono::NaiveDate, Period, f64)> {
    super::filed::interest_expense().iter().map(|r| (r.date, r.p, r.interest_expense_debt)).collect()
}

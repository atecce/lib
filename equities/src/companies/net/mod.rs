//! Cloudflare, Inc.: a network in front of the web's sites and
//! applications (content delivery, security, its own edge compute),
//! founded in 2009 and listed in September 2019. Its filings' statements,
//! as filed, from 2020, read by their XBRL elements (perl/elemental.pl):
//! no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1477333)];
/// It sells what it makes (its network, by subscription).
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements};

    fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 1_000.0 }

    /// Every quarter from 2020: each statement's own arithmetic holds (to
    /// the thousand dollars it's filed in): what the element reader read
    /// is the statement as printed.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 27, "{}", incomes.len());
        for s in incomes {
            assert!(close(s.revenue - s.cost_of_revenue, s.gross_profit), "{}: gross profit", s.date);
            assert!(close(s.gross_profit - s.total_operating_expenses, s.operating_income), "{}: operating income", s.date);
            assert!(close(s.income_before_income_tax - s.income_tax_expense, s.net_income), "{}: net income", s.date);
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let funded = b.total_liabilities + b.temporary_equity_carrying_amount_attributable_to_parent.unwrap_or(0.0) + b.stockholders_equity;
            assert!(close(b.total_assets, funded), "{}: {} against {}", b.date, b.total_assets, funded);
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{}: {} against {}", c.date, sum, c.change_in_cash_and_cash_equivalents);
        }
    }
}

/// Its people from its insiders' Form 4s (crate::person): generated.
pub mod people;

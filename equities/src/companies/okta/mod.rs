//! Okta, Inc.: identity for the workforce and for customers (single
//! sign-on, multi-factor authentication, lifecycle management), sold by
//! subscription; founded in 2009, listed in April 2017. Its filings'
//! statements, as filed, from its first 10-Q, read by their XBRL elements
//! (perl/elemental.pl): no spec of its own. Its fiscal year ends January 31.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1660134)];
/// It sells what it makes (its identity service, by subscription).
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements};

    fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 1_000_000.0 }

    /// Every quarter from 2017: each statement's own arithmetic holds (to
    /// the million it's filed in since 2023; the thousand before): what the
    /// element reader read is the statement as printed.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 39, "{}", incomes.len());
        for s in incomes {
            if let Some(cost) = s.cost_of_revenue {
                assert!(close(s.revenue - cost, s.gross_profit), "{}: gross profit", s.date);
            }
            assert!(close(s.gross_profit - s.total_operating_expenses, s.operating_income), "{}: operating income", s.date);
            assert!(close(s.income_before_income_tax - s.income_tax_expense, s.net_income), "{}: net income", s.date);
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let funded = b.total_liabilities + b.temporary_equity_carrying_amount_attributable_to_parent.unwrap_or(0.0) + b.stockholders_equity;
            assert!(close(b.total_assets, funded), "{}: {} against {}", b.date, b.total_assets, funded);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{}: both sides", b.date);
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            // Its foreign cash's change in dollars too.
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities
                + c.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{}: {} against {}", c.date, sum, c.change_in_cash_and_cash_equivalents);
        }
    }
}

/// Its people from its insiders' Form 4s (crate::person): generated.
pub mod people;

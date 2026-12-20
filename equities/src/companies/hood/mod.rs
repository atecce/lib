//! Robinhood Markets, Inc.: a broker for retail investors (stocks,
//! options, crypto) with no commissions, paid largely by market makers
//! for its customers' orders (payment for order flow) and by interest on
//! its customers' cash and margin; listed in July 2021. Its filings'
//! statements, as filed, from its first 10-Q, read by their XBRL elements
//! (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1783879)];
/// It's paid for the orders it routes and on its customers' balances.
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

    /// Every quarter from 2021: each statement's own arithmetic holds (to
    /// the million it's filed in): a broker's, revenue less expenses
    /// before tax, without a gross profit.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 22, "{}", incomes.len());
        for s in incomes {
            // Its convertible notes and warrants, marked to market until its
            // IPO (2021): a loss of $528 million that June's quarter.
            // Its other income as printed: "Other expense (income), net" in
            // some filings, "Other income (expense)" in others, the figure
            // following the label, which the report page doesn't mark (the
            // XBRL instance's facts would): either sign, then.
            let operating = s.revenue - s.total_operating_expenses - s.fair_value_adjustment_of_convertible_debt_and_warrants.unwrap_or(0.0);
            let other = s.other_income_net.unwrap_or(0.0);
            assert!(close(operating + other, s.income_before_income_tax) || close(operating - other, s.income_before_income_tax),
                    "{}: {} ± {} against {}", s.date, operating, other, s.income_before_income_tax);
            // From 2026 a redeemable noncontrolling interest: the whole's net
            // income, then its own, the minority's share taken out.
            let whole = s.income_before_income_tax - s.income_tax_expense;
            if let Some(consolidated) = s.income_loss_from_continuing_operations_including_portion_attributable_to_noncontrolling_interest {
                assert!(close(whole, consolidated), "{}: the whole's net income", s.date);
                let minority = s.net_income_loss_attributable_to_redeemable_noncontrolling_interest.unwrap_or(0.0);
                assert!(close(consolidated - minority, s.net_income), "{}: its own net income", s.date);
            } else {
                assert!(close(whole, s.net_income), "{}: net income", s.date);
            }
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
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities
                + c.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents.unwrap_or(0.0);
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{}: {} against {}", c.date, sum, c.change_in_cash_and_cash_equivalents);
        }
    }
}

/// Its people from its insiders' Form 4s (crate::person): generated.
pub mod people;

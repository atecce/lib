//! Vertiv Holdings Co: the power and cooling equipment of data centers and
//! telecom networks (uninterruptible power supplies, switchgear and
//! busway, thermal management from room air to liquid cooling, racks),
//! and its service. Emerson's network power business until 2016, listed in
//! February 2020 by merging into GS Acquisition Holdings Corp, a blank-check
//! company. Its filings' statements, as filed, from its first 10-Q after
//! the merger (2020), read by their XBRL elements (perl/elemental.pl): no
//! spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1674101)];
/// It sells what it makes (power and thermal equipment, and its service).
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements};

    fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 2_000_000.0 }

    /// Every quarter from 2020: each statement's own arithmetic holds (to
    /// the million it's filed in, a tenth or two rounded). Its expenses,
    /// its losses and its tax are printed as costs, so subtracted.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 27, "{}", incomes.len());
        for s in incomes {
            let d = s.date;
            assert!(close(s.revenue_product + s.revenue_service, s.revenue), "{d}: products and services");
            assert!(close(s.cost_of_revenue_product + s.cost_of_revenue_service, s.cost_of_revenue), "{d}: their costs");
            let pretax = match s.operating_income {
                // From 2021: an operating profit, then interest and the
                // rest below it (the warrants' change in value, the tax
                // receivable agreement's gain, other non-operating lines).
                Some(operating) => {
                    let expenses = s.cost_of_revenue + s.sales_general_and_administrative
                        + s.amortization_of_intangible_assets_excluding_costs_of_sales.unwrap_or(0.0) + s.restructuring_and_other.unwrap_or(0.0)
                        + s.foreign_currency_transaction_gain_loss_before_tax.unwrap_or(0.0) + s.other_operating_income_expense_net.unwrap_or(0.0)
                        + s.asset_impairment_charges.unwrap_or(0.0);
                    assert!(close(s.revenue - expenses, operating), "{d}: operating profit {} against {operating}", s.revenue - expenses);
                    operating - s.interest_expense - s.gains_losses_on_extinguishment_of_debt.unwrap_or(0.0)
                        - s.fair_value_adjustment_of_warrants.unwrap_or(0.0) - s.gain_loss_on_tax_receivable_agreement.unwrap_or(0.0)
                        - s.other_income_net.unwrap_or(0.0)
                }
                // 2020's: costs and expenses in one list, "other
                // deductions, net" among them, no operating profit.
                None => s.revenue - s.cost_of_revenue - s.sales_general_and_administrative - s.other_general_expense.expect("other deductions")
                    - s.interest_expense - s.gains_losses_on_extinguishment_of_debt.unwrap_or(0.0),
            };
            assert!(close(pretax, s.income_before_income_tax), "{d}: income before tax {pretax} against {}", s.income_before_income_tax);
            let net = s.income_before_income_tax - s.income_tax_expense + s.income_loss_from_discontinued_operations_net_of_tax.unwrap_or(0.0);
            assert!(close(net, s.net_income), "{d}: net income {net} against {}", s.net_income);
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let d = b.date;
            // No minority: equity, the item, is the shareholders' alone.
            let equity = b.preferred_stock_value + b.common_stock_value + b.additional_paid_in_capital + b.retained_earnings_accumulated_deficit
                + b.accumulated_other_comprehensive_income_loss_net_of_tax + b.treasury_stock_common_value.unwrap_or(0.0);
            assert!(close(equity, b.stockholders_equity), "{d}: equity's parts {equity} against {}", b.stockholders_equity);
            assert!(close(b.total_assets, b.total_liabilities + b.stockholders_equity), "{d}: {} against {}", b.total_assets,
                    b.total_liabilities + b.stockholders_equity);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{d}: both sides");
        }
        // The quarter to September 30, 2021's statement page is missing
        // from the cache: one fewer.
        let flows = cash_flow_statements();
        assert_eq!(flows.len() + 1, incomes.len());
        for c in flows {
            let d = c.date;
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities
                + c.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{d}: {sum} against {}", c.change_in_cash_and_cash_equivalents);
            // Cash with restricted cash: the year's start, the change, the
            // period's end (the same element twice, the end by its label).
            // The first 10-Q of 2020 prints the end in parentheses, as if
            // negative.
            let end = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_ending_cash_cash_equivalents_and_restricted_cash;
            let end = if d == chrono::NaiveDate::from_ymd_opt(2020, 3, 31).unwrap() { -end } else { end };
            assert!(close(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents + c.change_in_cash_and_cash_equivalents, end),
                    "{d}: the start and the change against the end");
        }
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("VRT").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("vrt"), Some(crate::Issuer::Sec(1674101)));
    }
}

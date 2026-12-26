//! Talen Energy Corporation: an independent power producer in PJM, the
//! grid of the mid-Atlantic, whose largest plant is the Susquehanna
//! nuclear station, beside which it sold Amazon a data-center campus and
//! sells it the power. Its filings' statements, as filed, from the
//! reorganized company's first 10-Q (2024), read by their XBRL elements
//! (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1622536)];
/// It sells what it makes (electricity, and capacity to the grid).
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

    /// Every quarter from 2024: each statement's own arithmetic holds (to
    /// the million it's filed in, a million or two rounded). Its expenses
    /// and its tax are signed as they add, as the report pages print them.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 10, "{}", incomes.len());
        for s in incomes {
            let d = s.date;
            assert!(close(s.revenue_operating_revenue_capacity + s.revenue_energy_and_other + s.revenue_commodity_contracts_unrealized_gain_loss,
                          s.revenue), "{d}: capacity, energy and derivatives");
            assert!(close(s.operating_expense_fuel_used_and_purchased_power + s.amortization_of_nuclear_fuel_lease
                          + s.unrealized_gain_loss_on_commodity_contracts_energy_expenses, s.energy_expenses), "{d}: energy expenses");
            // Lines a filing has only some years (impairments, the
            // restructuring after its bankruptcy), zero where absent.
            let operating = s.revenue + s.energy_expenses + s.operation_maintenance_and_development_expense
                + s.general_and_administrative_expense + s.depreciation_and_amoritization + s.other_operating_income_expense_net
                + s.impairment_of_long_lived_assets_held_for_use.unwrap_or(0.0) + s.other_cost_and_expense_operating.unwrap_or(0.0)
                + s.restructuring_and_other.unwrap_or(0.0);
            assert!(close(operating, s.operating_income), "{d}: operating income {operating} against {}", s.operating_income);
            let pretax = s.operating_income + s.gain_loss_on_nuclear_decommissioning_trust_funds_net + s.interest_and_debt_expense
                + s.gain_loss_on_disposition_of_assets_and_other_miscellaneous_expenses_net.unwrap_or(0.0) + s.other_income_net
                + s.reorganization_items.unwrap_or(0.0) + s.variable_interest_entity_initial_consolidation_gain_or_loss.unwrap_or(0.0);
            assert!(close(pretax, s.income_before_income_tax), "{d}: income before tax {pretax} against {}", s.income_before_income_tax);
            // The whole's net income, tagged ProfitLoss or NetIncomeLoss as
            // the filing chose; the minority's share, where it had one, a
            // "Less:" whose sign the page doesn't mark, so either.
            let whole = s.profit_loss.or(s.net_income).expect("a net income");
            assert!(close(s.income_before_income_tax + s.income_tax_expense, whole), "{d}: net income");
            if let (Some(minority), Some(own)) = (s.net_income_loss_attributable_to_noncontrolling_interest, s.net_income) {
                assert!(close(whole - minority, own) || close(whole + minority, own), "{d}: its own net income");
            }
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let d = b.date;
            // Equity, the item, is the whole's (the reader's: the last of
            // equity's elements); Talen's own where a minority held some.
            if let (Some(own), Some(minority)) = (b.total_stockholders_equity, b.minority_interest) {
                assert!(close(own + minority, b.stockholders_equity), "{d}: equity");
            }
            let equity = b.common_stock_value + b.additional_paid_in_capital + b.retained_earnings_accumulated_deficit
                + b.accumulated_other_comprehensive_income_loss_net_of_tax;
            assert!(close(equity, b.total_stockholders_equity.unwrap_or(b.stockholders_equity)), "{d}: its own equity's parts");
            assert!(close(b.total_assets, b.total_liabilities + b.stockholders_equity), "{d}: {} against {}", b.total_assets,
                    b.total_liabilities + b.stockholders_equity);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{d}: both sides");
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            let d = c.date;
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{d}: {sum} against {}", c.change_in_cash_and_cash_equivalents);
            // Cash with restricted cash: the year's start, the change, the
            // period's end (the same element twice, the end by its label).
            let end = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_end_of_period_cash_and_cash_equivalents_and_restricted_cash_and_cash_equivalents;
            assert!(close(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents + c.change_in_cash_and_cash_equivalents, end),
                    "{d}: the start and the change against the end");
        }
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("TLN").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("tln"), Some(crate::Issuer::Sec(1622536)));
    }
}

//! Eaton Corporation plc: electrical equipment for data centers, utilities
//! and buildings (switchgear, power distribution, uninterruptible power
//! supplies, circuit protection), and aerospace and vehicle components.
//! Domiciled in Ireland since it bought Cooper Industries in November
//! 2012, the plc files under its own CIK from then. Its filings'
//! statements, as filed, from its 10-Q for the quarter to June 30, 2015,
//! read by their XBRL elements (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1551182)];
/// It sells what it makes (electrical equipment, and its service).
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

    /// Every quarter from the second of 2015: each statement's own
    /// arithmetic holds (to the million it's filed in, a million or two
    /// rounded). Its costs, its interest, its other expense (whichever way
    /// its label reads: "Other income - net" in some filings, "Other expense
    /// (income) - net" in others) and the 2018 arbitration decision are
    /// printed as costs, so subtracted; the gains on businesses sold as they
    /// add; the minority's share as negative.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 46, "{}", incomes.len());
        for s in incomes {
            let d = s.date;
            // Net interest, one line under three elements over the years.
            let interest = s.net_interest_income.or(s.interest_expense_operating).or(s.interest_expense).expect("interest");
            let pretax = s.revenue - s.cost_of_revenue - s.sales_general_and_administrative - s.research_and_development - interest
                - s.other_income_net - s.gain_loss_related_to_litigation_settlement.unwrap_or(0.0)
                + s.deconsolidation_gain_or_loss_amount.unwrap_or(0.0) + s.gain_loss_on_sale_of_business.unwrap_or(0.0);
            assert!(close(pretax, s.income_before_income_tax), "{d}: income before tax {pretax} against {}", s.income_before_income_tax);
            assert!(close(s.income_before_income_tax - s.income_tax_expense, s.profit_loss), "{d}: net income");
            assert!(close(s.profit_loss + s.net_income_loss_attributable_to_noncontrolling_interest, s.net_income), "{d}: Eaton's own");
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let d = b.date;
            // Eaton's own equity, one element under two wordings: the
            // 10-Qs' "Eaton shareholders' equity" to 2018's, the "Total" of
            // its parts (the 10-Ks', and every filing's from 2019).
            let eaton = b.total_eaton_shareholders_equity.or(b.eaton_shareholders_equity).expect("Eaton's equity");
            assert!(close(eaton + b.minority_interest, b.stockholders_equity), "{d}: equity");
            if b.total_eaton_shareholders_equity.is_some() {
                let parts = b.common_stock_value_outstanding.unwrap() + b.additional_paid_in_capital_common_stock.unwrap()
                    + b.retained_earnings_accumulated_deficit.unwrap() + b.accumulated_other_comprehensive_income_loss_net_of_tax.unwrap()
                    + b.deferred_compensation_equity.unwrap();
                assert!(close(parts, eaton), "{d}: its own equity's parts {parts} against {eaton}");
            }
            let liabilities = b.total_current_liabilities + b.total_non_current_liabilities;
            assert!(close(b.total_assets, liabilities + b.stockholders_equity), "{d}: {} against {}", b.total_assets,
                    liabilities + b.stockholders_equity);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{d}: both sides");
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            let d = c.date;
            let fx = c.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents
                .or(c.effect_of_exchange_rate_on_cash_and_cash_equivalents).unwrap_or(0.0);
            // From 2020 to 2022, the change in the cash of the businesses
            // held for sale, a line of its own.
            let held_for_sale = c.cash_cash_equivalents_restricted_cashand_restricted_cash_equivalents_period_increase_decrease_disposal_group_including_discontinued_operations
                .unwrap_or(0.0);
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities
                + fx + held_for_sale;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{d}: {sum} against {}", c.change_in_cash_and_cash_equivalents);
            // The year's start, the change, the period's end (the same
            // element twice, the end by its label): cash alone to June 30,
            // 2020, then cash with restricted cash.
            let start = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents.or(c.cash_and_cash_equivalents).expect("start");
            let end = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_at_the_end_of_the_period
                .or(c.cash_and_cash_equivalents_cash_at_the_end_of_the_period).expect("end");
            assert!(close(start + c.change_in_cash_and_cash_equivalents, end), "{d}: the start and the change against the end");
        }
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("ETN").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("etn"), Some(crate::Issuer::Sec(1551182)));
    }
}

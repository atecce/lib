//! GE Vernova Inc.: General Electric's energy businesses, spun off and
//! listed in April 2024: gas turbines and nuclear and hydro equipment
//! (Power), onshore and offshore wind turbines (Wind), and the equipment
//! and software of the grid (Electrification). Its filings' statements, as
//! filed, from its first 10-Q, read by their XBRL elements
//! (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1996810)];
/// It sells what it makes (turbines and grid equipment, and their service).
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
    /// the million it's filed in, a million or two rounded).
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 11, "{}", incomes.len());
        for s in incomes {
            assert!(close(s.revenue_product + s.revenue_service, s.revenue), "{}: equipment and services", s.date);
            assert!(close(s.revenue - s.cost_of_revenue, s.gross_profit), "{}: gross profit", s.date);
            assert!(close(s.gross_profit - s.sales_general_and_administrative - s.research_and_development, s.operating_income),
                    "{}: operating income", s.date);
            // Its non-operating lines as printed, each signed as it adds.
            let other = s.interest_and_other_financial_charges + s.benefit_cost_income_nonoperating + s.other_income_net;
            assert!(close(s.operating_income + other, s.income_before_income_tax), "{}: income before tax", s.date);
            assert!(close(s.income_before_income_tax - s.income_tax_expense, s.profit_loss), "{}: the whole's net income", s.date);
            // The minority's share as printed, "Less: net income (loss)
            // attributable to noncontrolling interests": a deduction whose
            // sign the report page doesn't mark, so either.
            let minority = s.net_income_loss_attributable_to_noncontrolling_interest;
            assert!(close(s.profit_loss - minority, s.net_income) || close(s.profit_loss + minority, s.net_income),
                    "{}: its own net income", s.date);
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            // Its equity: GE Vernova's own and the minority's, the item the
            // whole (the reader's: the last of equity's elements).
            assert!(close(b.total_equity_attributable_to_ge_vernova + b.minority_interest, b.stockholders_equity), "{}: equity", b.date);
            assert!(close(b.total_assets, b.total_liabilities + b.stockholders_equity), "{}: {} against {}", b.date, b.total_assets,
                    b.total_liabilities + b.stockholders_equity);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{}: both sides", b.date);
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities
                + c.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_including_disposal_group_and_discontinued_operations;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{}: {} against {}", c.date, sum, c.change_in_cash_and_cash_equivalents);
        }
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("GEV").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("gev"), Some(crate::Issuer::Sec(1996810)));
    }
}

//! Constellation Energy Corporation: the largest operator of nuclear
//! plants in the US, with gas, hydro, wind and solar beside them, which
//! sells their power and gas to the grid and to businesses; spun off from
//! Exelon in February 2022, it bought Calpine's gas fleet in 2026. Its
//! filings' statements, as filed, from its first 10-Q (2022), read by
//! their XBRL elements (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1868275)];
/// It sells what it makes (electricity, and capacity to the grid).
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

/// Its revenue by segment from the segment note's page, by element.
pub mod filed_segments;

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements};

    fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 2_000_000.0 }

    /// Every quarter from 2022: each statement's own arithmetic holds (to
    /// the million it's filed in, a million or two rounded). Its expenses
    /// are printed as costs, its interest and other deductions as they add,
    /// its tax as an expense.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 19, "{}", incomes.len());
        for s in incomes {
            let d = s.date;
            let operating = s.revenue - s.costs_and_expenses + s.gain_loss_on_sale_of_other_assets.unwrap_or(0.0);
            assert!(close(operating, s.operating_income), "{d}: operating income {operating} against {}", s.operating_income);
            assert!(close(s.operating_income + s.total_other_income_net, s.income_before_income_tax), "{d}: income before tax");
            let whole = s.income_before_income_tax - s.income_tax_expense + s.income_loss_from_equity_method_investments.unwrap_or(0.0);
            assert!(close(whole, s.profit_loss), "{d}: net income {whole} against {}", s.profit_loss);
            // The minority's share, a line whose sign the page doesn't mark.
            let minority = s.net_income_loss_attributable_to_noncontrolling_interest;
            assert!(close(s.profit_loss - minority, s.net_income) || close(s.profit_loss + minority, s.net_income), "{d}: its own net income");
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let d = b.date;
            // Equity, the item, is the whole's (the reader's: the last of
            // equity's elements); the Corporation's own is the shareholders'.
            assert!(close(b.total_shareholders_equity + b.minority_interest, b.stockholders_equity), "{d}: equity");
            // 2022's balance sheets print a zero "Predecessor Member's
            // Equity" line, Generation's under Exelon.
            let equity = b.common_stock_value + b.retained_earnings_accumulated_deficit
                + b.accumulated_other_comprehensive_income_loss_net_of_tax + b.members_capital.unwrap_or(0.0);
            assert!(close(equity, b.total_shareholders_equity), "{d}: its own equity's parts");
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
            let end = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_restricted_cash_and_cash_equivalents_at_end_of_period;
            assert!(close(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents + c.change_in_cash_and_cash_equivalents, end),
                    "{d}: the start and the change against the end");
        }
    }

    /// The statements read are the Corporation's, not Generation's: its
    /// common stock, which Generation (an LLC) doesn't have, on every
    /// balance sheet, and Generation's own figures, where a page carries
    /// them, in fields of their own.
    #[test]
    fn it_reads_the_corporation() {
        for b in balance_sheets() {
            assert!(b.common_stock_value > 0.0, "{}", b.date);
        }
        assert!(balance_sheets().iter().any(|b| b.total_assets_constellation_energy_generation_llc.is_some()));
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("CEG").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("ceg"), Some(crate::Issuer::Sec(1868275)));
    }
}

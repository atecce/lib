//! Vistra Corp.: a power generator and retailer, the largest in Texas
//! (ERCOT), with gas, coal, solar and batteries across PJM, New York, New
//! England and California, and nuclear since it bought Energy Harbor in
//! 2024; it sells their power to the grid and, as TXU Energy and other
//! brands, to homes and businesses. It emerged from Energy Future
//! Holdings' bankruptcy in October 2016 and merged with Dynegy in April
//! 2018. Its filings' statements, as filed, from its first 10-Q (2017),
//! read by their XBRL elements (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1692819)];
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

    /// Every quarter from 2017: each statement's own arithmetic holds (to
    /// the million it's filed in, a million or two rounded). Its expenses
    /// and its tax are signed as they add. 2017's filings put their own
    /// columns on the successor member (fresh-start's), fields of their
    /// own: those are read where the plain ones are absent.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 39, "{}", incomes.len());
        for s in incomes {
            let d = s.date;
            let successor = s.revenue.is_none();
            let v = |plain: Option<f64>, own: Option<f64>| if successor { own } else { plain }.unwrap_or(0.0);
            let revenue = v(s.revenue, s.revenue_successor);
            assert!(revenue > 0.0, "{d}: revenue");
            // Lines a filing has only some years (impairments, the hedging
            // line of 2017, the tax receivable agreement), zero where absent.
            let operating = revenue + v(s.cost_of_fuel_purchased_power_and_delivery, s.cost_of_fuel_purchased_power_and_delivery_successor)
                + v(None, s.commodity_trading_and_price_risk_management_activity_net_successor)
                + v(s.other_cost_and_expense_operating, s.other_cost_and_expense_operating_successor)
                + v(s.depreciation_and_amoritization, s.depreciation_and_amoritization_successor)
                + v(s.sales_general_and_administrative, s.sales_general_and_administrative_successor)
                + v(s.impairment_of_long_lived_assets_held_for_use, s.impairment_of_long_lived_assets_held_for_use_successor)
                + v(None, s.goodwill_impairment_loss_successor);
            let operating_income = v(s.operating_income, s.operating_income_successor);
            assert!(close(operating, operating_income), "{d}: operating income {operating} against {operating_income}");
            let pretax = operating_income + v(s.other_income_net, s.other_income_net_successor)
                + v(s.other_nonoperating_expense, s.other_nonoperating_expense_successor)
                + v(None, s.investment_income_interest_and_dividend_successor)
                + v(s.interest_expense, s.interest_expense_successor) + v(s.net_interest_income, None)
                + v(None, s.accretion_expense_successor)
                + v(s.impacts_of_tax_receivable_agreement, s.impacts_of_tax_receivable_agreement_successor)
                + v(None, s.reorganization_items_successor)
                + v(s.income_loss_from_equity_method_investments, s.income_loss_from_equity_method_investments_successor);
            // Income before taxes, tagged in 2026 IncomeLossAttributableToParent.
            let before_tax = v(s.income_before_income_tax.or(s.income_loss_attributable_to_parent), s.income_before_income_tax_successor);
            assert!(close(pretax, before_tax), "{d}: income before tax {pretax} against {before_tax}");
            // The whole's net income: ProfitLoss, or from 2026 (no minority
            // left) only Vistra's own, NetIncomeLoss.
            let whole = v(s.profit_loss.or(s.net_income_loss), s.profit_loss_successor);
            assert!(close(before_tax + v(s.income_tax_expense, s.income_tax_expense_successor), whole), "{d}: net income");
            // Vistra's own: NetIncomeLoss, the field `net_income` to 2021;
            // from 2022 `net_income_loss`, and `net_income` (the item) is
            // what's left to common stock after the preferred dividends.
            let own = if successor { s.net_income_successor } else { s.net_income_loss.or(s.net_income) };
            if let Some(own) = own {
                // The minority's share, a "Less:" whose sign the page
                // doesn't mark, so either.
                let minority = v(s.net_income_loss_attributable_to_noncontrolling_interest, s.net_income_loss_attributable_to_noncontrolling_interest_successor);
                assert!(close(whole - minority, own) || close(whole + minority, own), "{d}: its own net income");
                if let (Some(preferred), Some(common)) = (s.preferred_stock_dividends_income_statement_impact, s.net_income) {
                    assert!(close(own + preferred, common), "{d}: to common stock");
                }
            }
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let d = b.date;
            // Equity, the item, takes whichever of the two equity elements
            // came first: total equity until the minority (2018's second
            // quarter) and in the 2018 10-K, where Vistra's own is
            // `total_equity`; Vistra's own otherwise, the total then
            // `stockholders_equity_total_equity`.
            let (own, whole) = match (b.total_equity, b.stockholders_equity_total_equity) {
                (Some(own), _) => (own, b.stockholders_equity),
                (None, Some(whole)) => (b.stockholders_equity, whole),
                (None, None) => (b.stockholders_equity, b.stockholders_equity),
            };
            assert!(close(own + b.minority_interest.unwrap_or(0.0), whole), "{d}: equity");
            // Its own equity's parts: preferred stock from 2021, treasury
            // stock from 2019.
            let parts = b.common_stock_value + b.additional_paid_in_capital_common_stock + b.retained_earnings_accumulated_deficit
                + b.accumulated_other_comprehensive_income_loss_net_of_tax + b.preferred_stock_value.unwrap_or(0.0)
                + b.treasury_stock_common_value.unwrap_or(0.0);
            assert!(close(parts, own), "{d}: its own equity's parts {parts} against {own}");
            // The Vistra Vision minority's redeemable interest, between
            // liabilities and equity, on 2024's third quarter's balance sheet.
            let right = b.total_liabilities + b.redeemable_noncontrolling_interest_equity_carrying_amount.unwrap_or(0.0) + whole;
            assert!(close(b.total_assets, right), "{d}: {} against {right}", b.total_assets);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{d}: both sides");
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            let d = c.date;
            if c.net_cash_provided_by_operating_activities.is_none() {
                // 2017's, on the successor member, of cash without restricted
                // cash (before ASU 2016-18).
                let change = c.change_in_cash_and_cash_equivalents_successor.unwrap();
                let sum = c.net_cash_provided_by_operating_activities_successor.unwrap() + c.net_cash_used_in_investing_activities_successor.unwrap()
                    + c.net_cash_used_in_financing_activities_successor.unwrap();
                assert!(close(sum, change), "{d}: {sum} against {change}");
                let end = c.cash_and_cash_equivalents_successor_cash_and_cash_equivalents8212_ending_balance.unwrap();
                assert!(close(c.cash_and_cash_equivalents_successor.unwrap() + change, end), "{d}: the start and the change against the end");
                continue;
            }
            let change = c.change_in_cash_and_cash_equivalents.unwrap();
            let sum = c.net_cash_provided_by_operating_activities.unwrap() + c.net_cash_used_in_investing_activities.unwrap()
                + c.net_cash_used_in_financing_activities.unwrap();
            assert!(close(sum, change), "{d}: {sum} against {change}");
            // Cash with restricted cash: the year's start, the change, the
            // period's end (the same element twice, the end by its label,
            // which changed: three fields).
            let end = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_current_and_noncurrent8212_ending_balance
                .or(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash8212_ending_balance)
                .or(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_ending_balance_successor)
                .expect("the period's end");
            assert!(close(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents.unwrap() + change, end),
                    "{d}: the start and the change against the end");
        }
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("VST").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("vst"), Some(crate::Issuer::Sec(1692819)));
    }
}

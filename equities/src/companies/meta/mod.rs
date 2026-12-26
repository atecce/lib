//! Meta Platforms, Inc.: Facebook, Instagram, Messenger and WhatsApp,
//! paid for by advertising (the Family of Apps), and Reality Labs, its
//! headsets and glasses; Facebook, Inc. until October 2021, listed since
//! May 2012. Here for its data centers, among the largest capital spending
//! of any company: its servers, buildings and construction in progress.
//! Its filings' statements, as filed, from its 10-Q for the quarter to June
//! 30, 2015, read by their XBRL elements (perl/elemental.pl): no spec of its
//! own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1326801)];
/// It sells what it makes (advertising in its apps, and its devices).
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

/// Its revenue by region, by what it sells and by segment, and its
/// segments' income, from the revenue and segment notes' pages, by element.
pub mod filed_revenue;

/// Its property and equipment by kind at each quarter's end, from the
/// property note's page, by element.
pub mod filed_property;

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements, CashFlowStatement};

    fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 2_000_000.0 }

    /// Its cash at the period's end: cash and cash equivalents until 2017,
    /// with restricted cash from 2018 (the beginning's element with the
    /// end's label, a field per wording).
    fn cash_at_end(c: &CashFlowStatement) -> f64 {
        c.cash_and_cash_equivalents_cash_and_cash_equivalents_at_end_of_period
            .or(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_at_end_of_the_period)
            .or(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_and_restricted_cash_equivalents_at_end_of_the_period)
            .or(c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents_at_end_of_the_period)
            .expect("cash at the end")
    }

    /// Every quarter from the second of 2015: each statement's own
    /// arithmetic holds (to the million it's filed in). Its costs are
    /// printed as costs, its tax as an expense, its other income as it adds.
    #[test]
    fn its_statements_add_up() {
        let incomes = income_statements();
        assert!(incomes.len() >= 46, "{}", incomes.len());
        for s in incomes {
            let d = s.date;
            let costs = s.cost_of_revenue + s.research_and_development + s.selling_and_marketing_expense + s.general_and_administrative_expense;
            assert!(close(costs, s.costs_and_expenses), "{d}: costs {costs} against {}", s.costs_and_expenses);
            assert!(close(s.revenue - s.costs_and_expenses, s.operating_income), "{d}: income from operations");
            assert!(close(s.operating_income + s.total_other_income_net, s.income_before_income_tax), "{d}: income before tax");
            // Through the 2020 10-K the page prints, below net income, the
            // Class A and B stockholders' share of it, less the participating
            // securities' (a few million): the reader takes that, the
            // income item's last element, for net income, and net income
            // itself is `net_income_loss`.
            let whole = s.net_income_loss.unwrap_or(s.net_income);
            assert!(close(s.income_before_income_tax - s.income_tax_expense, whole), "{d}: net income");
            let participating = s.undistributed_earnings_loss_allocated_to_participating_securities_basic.unwrap_or(0.0);
            assert!(close(s.net_income + participating, whole), "{d}: the stockholders' share");
        }
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), incomes.len());
        for b in sheets {
            let d = b.date;
            // No minority: equity, the item, is the stockholders' alone.
            // Its common stock and paid-in capital are two lines until the
            // first 10-Q of 2026, one after.
            let paid_in = b.common_stocks_including_additional_paid_in_capital
                .unwrap_or_else(|| b.common_stock_value.unwrap() + b.additional_paid_in_capital.unwrap());
            let equity = paid_in + b.retained_earnings_accumulated_deficit + b.accumulated_other_comprehensive_income_loss_net_of_tax;
            assert!(close(equity, b.stockholders_equity), "{d}: equity's parts {equity} against {}", b.stockholders_equity);
            assert!(close(b.total_assets, b.total_liabilities + b.stockholders_equity), "{d}: {} against {}", b.total_assets,
                    b.total_liabilities + b.stockholders_equity);
            assert!(close(b.total_assets, b.liabilities_and_stockholders_equity), "{d}: both sides");
        }
        let flows = cash_flow_statements();
        assert_eq!(flows.len(), incomes.len());
        for c in flows {
            let d = c.date;
            let fx = c.effect_of_exchange_rate_on_cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents
                .or(c.effect_of_exchange_rate_on_cash_and_cash_equivalents).expect("exchange rates' effect");
            let sum = c.net_cash_provided_by_operating_activities + c.net_cash_used_in_investing_activities + c.net_cash_used_in_financing_activities + fx;
            assert!(close(sum, c.change_in_cash_and_cash_equivalents), "{d}: {sum} against {}", c.change_in_cash_and_cash_equivalents);
            // The year's start: with restricted cash from 2018.
            let start = c.cash_cash_equivalents_restricted_cash_and_restricted_cash_equivalents
                .or(c.cash_and_cash_equivalents).expect("cash at the start");
            assert!(close(start + c.change_in_cash_and_cash_equivalents, cash_at_end(&c)), "{d}: the start and the change against the end");
            // Its capital spending, every period: purchases of property and
            // equipment, a negative.
            assert!(c.purchases_related_to_property_and_equipment_and_intangible_assets < 0.0, "{d}: capital spending");
        }
    }

    /// Its book, by ticker (companies::filed_reported): revenue and equity.
    #[test]
    fn it_has_its_book() {
        use crate::item::Item;
        let r = crate::companies::filed_reported("META").unwrap();
        assert!(r.iter().any(|x| x.item == Item::StockholdersEquity));
        assert!(r.iter().any(|x| x.item == Item::Revenue));
        assert_eq!(crate::companies::issuer_of("meta"), Some(crate::Issuer::Sec(1326801)));
    }
}

//! Robinhood's statements as it presents them, each line as filed, in
//! dollars, from its first 10-Q (2021): their structs and each filing's
//! generated together, by element (filed.rs, perl/elemental.pl); here,
//! what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("HOOD") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("HOOD") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("HOOD") }
    fn period(&self) -> Period { self.p }
}

pub use super::filed::RevenueBySource;

impl crate::Statement for RevenueBySource {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("HOOD") }
    fn period(&self) -> Period { self.p }
}

impl crate::breakdown::Breakdown for RevenueBySource {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by source: what each kind of trade brings (options,
    /// crypto, equities, event contracts: largely what market makers pay
    /// for its customers' orders), the interest on its customers' balances,
    /// and the rest (Gold subscriptions, proxy services).
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let line = |name, v| Line::new(Measure::Revenue, Axis::Product, name, v);
        let mut out = vec![
            line("Options", self.revenue_options),
            line("Crypto", self.revenue_cryptocurrencies),
            line("Equities", self.revenue_equities),
        ];
        if let Some(v) = self.revenue_event_contracts { out.push(line("Event contracts", v)) }
        if let Some(v) = self.revenue_other_transaction_based_revenues { out.push(line("Other transaction-based", v)) }
        out.push(line("Net interest", self.net_interest_income));
        // Gold, its subscription (under three names over the years): a line
        // of its own to 2024, within "other revenues" after; which one, the
        // filing's own sum says (without Gold it already makes the total).
        let other = self.revenue_financial_service_other;
        match self.revenue_subscription_revenues.or(self.revenue_gold_subscription_revenues).or(self.revenue_robinhood_gold_subscription_revenues) {
            Some(gold) => {
                let without: f64 = out.iter().map(|l| l.value).sum::<f64>() + other;
                let within = (without - self.revenue).abs() <= 1_000_000.0;
                out.push(line("Gold subscriptions", gold));
                out.push(line("Other", if within { other - gold } else { other }));
            }
            None => out.push(line("Other", other)),
        }
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

/// Its breakdowns, for its page: revenue by source, each quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    crate::breakdown::series(super::filed::revenue_by_source())
}

#[cfg(test)]
mod tests {
    use crate::breakdown::Breakdown;

    /// Every quarter its sources add to its total net revenues (to the
    /// million it's filed in).
    #[test]
    fn its_sources_add_up() {
        let all = super::super::filed::revenue_by_source();
        assert!(all.len() >= 22, "{}", all.len());
        for r in all {
            let sum: f64 = r.lines().iter().map(|l| l.value).sum();
            assert!((sum - r.revenue).abs() <= 1_000_000.0, "{}: {} against {}", r.date, sum, r.revenue);
        }
    }
}

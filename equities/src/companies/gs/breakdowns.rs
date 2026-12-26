//! Goldman Sachs's statements as breakdowns (crate::breakdown), for the
//! asset manager's page: what it holds and what it earns on it, by kind,
//! from its typed statements (filed.rs: balance_sheet.spec,
//! income_statement.spec). Named as JPMorgan's are where they're the same.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::BalanceSheet as BS;
use crate::Period;

use super::{filed, BalanceSheet, IncomeStatement};
use super::{BalanceSheetFigures as _, IncomeFigures as _};

impl Breakdown for BalanceSheet {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    /// Its assets by kind: what it lends against securities (reverse repos,
    /// securities borrowed, its business since it began in commercial
    /// paper), its trading book, its loans, its investments, cash, what its
    /// customers owe it, the rest. Its trading assets are one line where
    /// filed so (Option).
    fn lines(&self) -> Vec<Line> {
        let line = |name, v| Line::new(Measure::Assets, Axis::Kind, name, v);
        let mut out = vec![line("Reverse repos and securities borrowed", self.collateralized_agreements())];
        if let Some(t) = self.trading_assets { out.push(line("Trading assets", t)) }
        out.extend([
            line("Loans", self.loans),
            line("Investment securities", self.investments()),
            line("Cash", self.cash_and_cash_equivalents),
            line("Customer and other receivables", self.customer_and_other_receivables),
            line("Other", self.other_assets),
        ]);
        out
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Assets && axis == Axis::Kind).then(|| self.total_assets())
    }
}

impl Breakdown for IncomeStatement {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by kind: its trading (market making), advising and
    /// underwriting, managing others' money, fees and commissions, its own
    /// investments (other principal transactions), and net interest income.
    fn lines(&self) -> Vec<Line> {
        let line = |name, v| Line::new(Measure::Revenue, Axis::Kind, name, v);
        vec![
            line("Trading (market making)", self.market_making),
            line("Net interest income", self.net_interest_income()),
            line("Investment banking fees", self.investment_banking),
            line("Investment management", self.investment_management),
            line("Commissions and fees", self.commissions_and_fees),
            line("Its own investments", self.other_principal_transactions),
        ]
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Kind).then(|| self.total_net_revenues())
    }
}

/// Its assets by kind, each quarter's end, and its revenue by kind, each
/// quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    use crate::breakdown::series;
    let mut all = series(filed::balance_sheets());
    all.extend(series(filed::income_statements()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its charts: what it holds, then what it earns on it, every quarter
    /// from 2019 (a 10-K's fourth quarter its year less three).
    #[test]
    fn its_panels() {
        let all = series();
        let panels = crate::breakdown::panels(&all);
        let titles: Vec<String> = panels.iter().map(|p| p.title()).collect();
        assert_eq!(titles, ["assets by kind, each quarter", "revenue by kind, each quarter"]);
        let trading = all.iter().find(|s| s.measure == Measure::Revenue && s.name == "Trading (market making)").unwrap();
        assert!(trading.quarters.len() >= 28, "{}", trading.quarters.len());
        for w in trading.quarters.windows(2) {
            let days = (w[1].0 - w[0].0).num_days();
            assert!((89..=92).contains(&days), "{} then {}", w[0].0, w[1].0);
        }
    }
}

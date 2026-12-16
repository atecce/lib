//! Berkshire as an asset manager (crate::company::Business::AssetManager):
//! what it holds and what its businesses earn, each filing's tables typed
//! (filed_holdings.rs, from equity_securities_at_fair_value.spec,
//! equity_securities_at_cost.spec and earnings_by_business.spec; and
//! filed_concentrations.rs, its investments note's sentence naming its
//! largest holdings, by perl/concentrations.pl), each a
//! crate::breakdown::Breakdown.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

use super::filed_concentrations;
use super::filed_holdings as filed;

/// What a holdings table's figures are: what the holdings would fetch, or
/// what they cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis { FairValue, Cost }

/// Its equity securities by industry at a quarter's end, as its
/// investments note tables them from 2011 (in dollars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquitySecurities {
    pub date: NaiveDate,
    pub basis: Basis,
    pub banks_insurance_and_finance: f64,
    pub consumer_products: f64,
    pub commercial_industrial_and_other: f64,
}

impl EquitySecurities {
    /// The industries' sum: the note's total, which it prints unlabelled.
    pub fn total(&self) -> f64 {
        self.banks_insurance_and_finance + self.consumer_products + self.commercial_industrial_and_other
    }
    fn measure(&self) -> Measure {
        match self.basis { Basis::FairValue => Measure::FairValue, Basis::Cost => Measure::Cost }
    }
}

impl Breakdown for EquitySecurities {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v| Line::new(self.measure(), Axis::Industry, name, v);
        vec![
            line("Banks, insurance and finance", self.banks_insurance_and_finance),
            line("Consumer products", self.consumer_products),
            line("Commercial, industrial and other", self.commercial_industrial_and_other),
        ]
    }
    fn total(&self, _: Measure, _: Axis) -> Option<f64> { None }
}

/// Where its equity securities are concentrated at a quarter's end, as its
/// investments note says it from 2013: its largest holdings' share of
/// their fair value together, and each holding, with its fair value to Q3
/// 2024 (from its 2024 10-K, only their names).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LargestHoldings {
    pub date: NaiveDate,
    /// Of the equity securities' fair value (0.69 is 69%).
    pub share_of_fair_value: f64,
    pub holdings: &'static [(&'static str, Option<f64>)],
}

impl Breakdown for LargestHoldings {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    fn lines(&self) -> Vec<Line> {
        self.holdings.iter().filter_map(|&(name, v)| v.map(|v| Line::new(Measure::FairValue, Axis::Holding, holding(name), v))).collect()
    }
    fn total(&self, _: Measure, _: Axis) -> Option<f64> { None }
}

/// A holding as charts name it: the company, without its "Inc.",
/// "Corporation", "Company" or leading "The" ("The Coca-Cola Company" is
/// "Coca-Cola").
fn holding(name: &'static str) -> &'static str {
    let name = name.strip_prefix("The ").unwrap_or(name);
    [" & Company", " Corporation", " Company", " Inc."].iter().fold(name, |n, end| n.strip_suffix(end).unwrap_or(n))
}

/// Its net earnings attributable to its shareholders by business over a
/// period (a 10-Q's quarter, a 10-K's year), after tax, as its
/// management's discussion tables them from 2009 (in dollars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarningsByBusiness {
    pub date: NaiveDate,
    pub p: Period,
    pub insurance_underwriting: f64,
    pub insurance_investment_income: f64,
    /// BNSF, from 2010.
    pub railroad: Option<f64>,
    /// Berkshire Hathaway Energy.
    pub utilities_and_energy: Option<f64>,
    pub manufacturing_service_and_retailing: Option<f64>,
    /// Shown apart to 2017.
    pub finance_and_financial_products: Option<f64>,
    pub investment_and_derivative_gains: Option<f64>,
    /// Pilot Travel Centers, from 2023 (in manufacturing, service and
    /// retailing before).
    pub pilot_travel_centers: Option<f64>,
    /// Its share of what it holds but doesn't control (Kraft Heinz,
    /// Occidental), from 2023.
    pub non_controlled_businesses: Option<f64>,
    /// 2017's deferred taxes remeasured at the new rate, once.
    pub tax_cuts_and_jobs_act: Option<f64>,
    /// Its stakes written down: Kraft Heinz, Q2 2025; Occidental too, in
    /// the year (negative).
    pub impairments: Option<f64>,
    pub other: Option<f64>,
    pub net_earnings: f64,
}

impl EarningsByBusiness {
    /// Its operating businesses' earnings: all but its investment gains
    /// and the one-time items beside them (2017's tax remeasurement, 2025's
    /// impairments of Kraft Heinz and Occidental), as Berkshire reads itself.
    pub fn operating_earnings(&self) -> f64 {
        self.net_earnings - self.investment_and_derivative_gains.unwrap_or(0.0) - self.tax_cuts_and_jobs_act.unwrap_or(0.0)
            - self.impairments.unwrap_or(0.0)
    }
}

impl Breakdown for EarningsByBusiness {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::OperatingEarnings, Axis::Segment, name, v));
        [
            line("Insurance underwriting", Some(self.insurance_underwriting)),
            line("Insurance investment income", Some(self.insurance_investment_income)),
            line("Railroad", self.railroad),
            line("Utilities and energy", self.utilities_and_energy),
            line("Manufacturing, service and retailing", self.manufacturing_service_and_retailing),
            line("Finance and financial products", self.finance_and_financial_products),
            line("Pilot Travel Centers", self.pilot_travel_centers),
            line("Non-controlled businesses", self.non_controlled_businesses),
            line("Other", self.other),
            self.investment_and_derivative_gains.map(|v| Line::new(Measure::InvestmentGains, Axis::Segment, "Investment and derivative gains", v)),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::OperatingEarnings && axis == Axis::Segment).then(|| self.operating_earnings())
    }
}

/// Its holdings by industry (at fair value and cost) and its largest by
/// company, each quarter's end, and its businesses' earnings and its
/// investment gains, each quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    use crate::breakdown::series;
    let mut all = series(filed::equity_securities_at_fair_value());
    all.extend(series(filed::equity_securities_at_cost()));
    all.extend(series(filed_concentrations::largest_holdings()));
    all.extend(series(filed::earnings_by_business()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breakdown::gaps;

    /// Its businesses' earnings and its gains add to its net earnings, in
    /// every filing from 2009; its holdings by industry are there every
    /// quarter from Q2 2011, at fair value and at cost; and its largest
    /// holdings are a share of their fair value that the industries' sum
    /// bears out (each holding's fair value under it).
    #[test]
    fn its_holdings_and_earnings_add_up() {
        let earnings = filed::earnings_by_business();
        assert!(earnings.len() >= 71, "{}", earnings.len());
        let found = gaps(earnings, 2.5e6);
        assert!(found.is_empty(), "{}", found.join("\n"));
        let (fair, cost) = (filed::equity_securities_at_fair_value(), filed::equity_securities_at_cost());
        assert!(fair.len() >= 62 && fair.len() == cost.len(), "{} {}", fair.len(), cost.len());
        let largest = filed_concentrations::largest_holdings();
        assert!(largest.len() >= 52, "{}", largest.len());
        let mut compared = 0;
        for l in largest {
            assert!(l.holdings.len() >= 3 && (0.4..0.95).contains(&l.share_of_fair_value), "{}: {:?}", l.date, l);
            let Some(f) = fair.iter().find(|f| f.date == l.date) else { continue };
            let named: f64 = l.holdings.iter().filter_map(|h| h.1).sum();
            if named > 0.0 {
                // The share is rounded to a percent, the values to $0.1bn.
                let share = named / f.total();
                assert!((share - l.share_of_fair_value).abs() < 0.015, "{}: {share} of {} against {}", l.date, f.total(), l.share_of_fair_value);
                compared += 1;
            }
        }
        assert!(compared >= 35, "{compared}");
    }

    /// Its charts: holdings by industry and by company, its businesses'
    /// earnings, its gains; Apple among its holdings, named shortly.
    #[test]
    fn its_panels() {
        let panels = crate::breakdown::panels(&series());
        let titles: Vec<String> = panels.iter().map(|p| p.title()).collect();
        for t in ["holdings at fair value by industry, each quarter", "holdings at fair value by holding, each quarter",
                  "operating earnings (after tax) by segment, each quarter"] {
            assert!(titles.iter().any(|x| x == t), "{titles:?}");
        }
        let held = panels.iter().find(|p| p.axis == Axis::Holding).unwrap();
        assert!(held.lines.iter().any(|l| l.name == "Apple"), "{:?}", held.lines.iter().map(|l| l.name).collect::<Vec<_>>());
    }
}

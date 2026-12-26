//! Vertiv's statements as it presents them, each line as filed, in dollars,
//! from its first 10-Q after the merger with GS Acquisition Holdings (2020):
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement, RevenueDisaggregation};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("VRT") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("VRT") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("VRT") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for RevenueDisaggregation {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("VRT") }
    fn period(&self) -> Period { self.p }
}

impl crate::breakdown::Breakdown for RevenueDisaggregation {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by region (its segments: the Americas, Asia Pacific, and
    /// Europe, Middle East & Africa), by product line, and by when it is
    /// earned (at a point in time, or over time). The regions are sales to
    /// customers, except in the 2023 10-K, whose page gives only each
    /// region's sales with those between regions (the reader's region field
    /// takes the first of the rows under it): there the eliminations are a
    /// line of their own. The product lines as each filing names them:
    /// critical infrastructure & solutions, services & spares and integrated
    /// rack solutions through 2023 (in the first 10-Q of 2020, services &
    /// software solutions and I.T. & Edge infrastructure for the last two);
    /// from 2024, products and services & spares.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let region = |name, v| Line::new(Measure::Revenue, Axis::Geography, name, v);
        let product = |name, v| Line::new(Measure::Revenue, Axis::Product, name, v);
        let kind = |name, v| Line::new(Measure::Revenue, Axis::Kind, name, v);
        let mut out = vec![
            region("Americas", self.revenue_americas_segment),
            region("Asia Pacific", self.revenue_asia_pacific_segment),
            region("Europe, Middle East & Africa", self.revenue_emea_segment),
        ];
        if let Some(gross) = self.revenue_operating_segments {
            out.push(region("Intersegment eliminations", self.revenue - gross));
        }
        for (name, v) in [
            ("Critical infrastructure & solutions", self.revenue_critical_infrastructure_and_solutions),
            ("Products", self.revenue_product_excluding_spares),
            ("Services & spares", self.revenue_services_and_spares),
            ("Services & software solutions", self.revenue_services_and_software_solutions),
            ("Integrated rack solutions", self.revenue_integrated_rack_solutions),
            ("I.T. & Edge infrastructure", self.revenue_it_and_edge_infrastructure),
        ] {
            if let Some(v) = v { out.push(product(name, v)) }
        }
        out.push(kind("Transferred at a point in time", self.revenue_transferred_at_point_in_time));
        out.push(kind("Transferred over time", self.revenue_transferred_over_time));
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

/// Its breakdowns, for its page: revenue by region, by product line and by
/// when it is earned, each quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    crate::breakdown::series(super::filed::revenue_disaggregation())
}

#[cfg(test)]
mod tests {
    use crate::breakdown::{Axis, Breakdown};

    /// Every quarter from 2020 its regions, its product lines, and its
    /// revenue by timing each add to its revenue (to the million it's filed
    /// in, a few tenths rounded), which is its income statement's.
    #[test]
    fn regions_and_lines_add_up() {
        let all = super::super::filed::revenue_disaggregation();
        assert!(all.len() >= 27, "{}", all.len());
        let incomes = super::super::filed::income_statements();
        for r in all {
            for axis in [Axis::Geography, Axis::Product, Axis::Kind] {
                let lines: Vec<_> = r.lines().into_iter().filter(|l| l.axis == axis).collect();
                assert!(lines.len() >= 2, "{} {:?}", r.date, axis);
                let sum: f64 = lines.iter().map(|l| l.value).sum();
                assert!((sum - r.revenue).abs() <= 1_000_000.0, "{} {:?}: {sum} against {}", r.date, axis, r.revenue);
            }
            let i = incomes.iter().find(|i| i.date == r.date && i.p == r.p).expect("its income statement");
            assert_eq!(i.revenue, r.revenue, "{}", r.date);
        }
    }
}

//! Tesla's revenues by source (its products and services) and by region,
//! and its segments' results: each filing's tables as typed structs
//! (filed_breakdowns.rs, from revenues_by_source.spec,
//! revenues_by_region.spec and segment_results.spec), each a
//! crate::breakdown::Breakdown.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

use super::filed_breakdowns as filed;

/// Revenues by source, as filed from 2018: automotive sales with and
/// without a resale value guarantee to 2022, as one since.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevenuesBySource {
    pub date: NaiveDate,
    pub p: Period,
    pub automotive_sales: Option<f64>,
    pub automotive_sales_without_resale_value_guarantee: Option<f64>,
    pub automotive_sales_with_resale_value_guarantee: Option<f64>,
    pub automotive_regulatory_credits: f64,
    pub energy_generation_and_storage_sales: f64,
    pub services_and_other: f64,
    pub total_revenues_from_sales_and_services: f64,
    pub automotive_leasing: f64,
    pub energy_generation_and_storage_leasing: f64,
    pub total_revenues: f64,
}

impl Breakdown for RevenuesBySource {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Product, name, v));
        [
            line("Automotive sales", self.automotive_sales),
            line("Automotive sales without resale value guarantee", self.automotive_sales_without_resale_value_guarantee),
            line("Automotive sales with resale value guarantee", self.automotive_sales_with_resale_value_guarantee),
            line("Automotive regulatory credits", Some(self.automotive_regulatory_credits)),
            line("Energy generation and storage sales", Some(self.energy_generation_and_storage_sales)),
            line("Services and other", Some(self.services_and_other)),
            line("Automotive leasing", Some(self.automotive_leasing)),
            line("Energy generation and storage leasing", Some(self.energy_generation_and_storage_leasing)),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Product).then_some(self.total_revenues)
    }
}

impl RevenuesBySource {
    /// Its sales and services (not its leasing), as its subtotal adds them.
    pub fn sales_and_services(&self) -> f64 {
        self.automotive_sales.unwrap_or(0.0) + self.automotive_sales_without_resale_value_guarantee.unwrap_or(0.0)
            + self.automotive_sales_with_resale_value_guarantee.unwrap_or(0.0) + self.automotive_regulatory_credits
            + self.energy_generation_and_storage_sales + self.services_and_other
    }
}

/// Revenues by region, as filed from 2014: Norway (to 2019) and the
/// Netherlands (2018-19) named; the rest "Other" to 2022, "Other
/// international" since.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevenuesByRegion {
    pub date: NaiveDate,
    pub p: Period,
    pub united_states: f64,
    pub china: f64,
    pub norway: Option<f64>,
    pub netherlands: Option<f64>,
    pub other: Option<f64>,
    pub other_international: Option<f64>,
    pub total: f64,
}

impl Breakdown for RevenuesByRegion {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Geography, name, v));
        [
            line("United States", Some(self.united_states)),
            line("China", Some(self.china)),
            line("Norway", self.norway),
            line("Netherlands", self.netherlands),
            line("Other", self.other),
            line("Other international", self.other_international),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Geography).then_some(self.total)
    }
}

/// Its two segments' revenues and gross profit, as filed from 2017 (their
/// cost of revenues too, since 2024). The table prints no totals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentResults {
    pub date: NaiveDate,
    pub p: Period,
    pub automotive_revenues: f64,
    pub automotive_cost_of_revenues: Option<f64>,
    pub automotive_gross_profit: f64,
    pub energy_revenues: f64,
    pub energy_cost_of_revenues: Option<f64>,
    pub energy_gross_profit: f64,
}

/// The segments' names, as charts give them.
const AUTOMOTIVE: &str = "Automotive";
const ENERGY: &str = "Energy generation and storage";

impl Breakdown for SegmentResults {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |m, name, v: Option<f64>| v.map(|v| Line::new(m, Axis::Segment, name, v));
        [
            line(Measure::Revenue, AUTOMOTIVE, Some(self.automotive_revenues)),
            line(Measure::CostOfRevenue, AUTOMOTIVE, self.automotive_cost_of_revenues),
            line(Measure::GrossProfit, AUTOMOTIVE, Some(self.automotive_gross_profit)),
            line(Measure::Revenue, ENERGY, Some(self.energy_revenues)),
            line(Measure::CostOfRevenue, ENERGY, self.energy_cost_of_revenues),
            line(Measure::GrossProfit, ENERGY, Some(self.energy_gross_profit)),
        ].into_iter().flatten().collect()
    }
    fn total(&self, _: Measure, _: Axis) -> Option<f64> { None }
}

/// Its revenues by source and by region, each quarter, and its segments'
/// revenues and gross margins (percent), as charts name them
/// ("revenue:product=Automotive leasing", "margin:segment=Automotive").
pub fn breakdowns() -> Vec<(String, Vec<(NaiveDate, f64)>)> {
    crate::breakdown::charted(&series())
}

/// Its breakdowns' lines, each quarter (breakdowns's, typed): the
/// segments' revenues and gross margins, not their costs and profits.
pub fn series() -> Vec<crate::breakdown::Series> {
    use crate::breakdown::{margins, series};
    let mut all = series(filed::revenues_by_source());
    all.extend(series(filed::revenues_by_region()));
    let segments = series(filed::segment_results());
    all.extend(segments.iter().filter(|s| s.measure == Measure::Revenue).cloned());
    all.extend(margins(&segments));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breakdown::gaps;

    /// Its segments keep their order from chart to chart: automotive first
    /// in revenue, and in gross margin too, though energy's is the higher.
    #[test]
    fn segments_keep_their_order() {
        let panels = crate::breakdown::panels(&series());
        let names = |m| panels.iter().find(|p| p.measure == m && p.axis == Axis::Segment).unwrap()
            .lines.iter().map(|l| l.name).collect::<Vec<_>>();
        assert_eq!(names(Measure::Revenue), [AUTOMOTIVE, ENERGY]);
        assert_eq!(names(Measure::GrossMargin), [AUTOMOTIVE, ENERGY]);
    }

    /// Each table's lines add to its totals; revenues by source's sales and
    /// services to its subtotal; each segment's revenues less its cost (where
    /// filed) are its gross profit; and the segments' revenues are the
    /// company's.
    #[test]
    fn each_table_adds_up() {
        let (sources, regions, segments) = (filed::revenues_by_source(), filed::revenues_by_region(), filed::segment_results());
        assert!(sources.len() >= 35 && regions.len() >= 42 && segments.len() >= 38);
        let mut found = gaps(sources, 1.5e6);
        found.extend(gaps(regions, 1.5e6));
        assert!(found.is_empty(), "{}", found.join("\n"));
        for s in sources {
            assert!((s.sales_and_services() - s.total_revenues_from_sales_and_services).abs() < 1.5e6, "{}", s.date);
        }
        for s in segments {
            if let Some(cost) = s.automotive_cost_of_revenues {
                assert!((s.automotive_revenues - cost - s.automotive_gross_profit).abs() < 1.5e6, "{}", s.date);
            }
            if let Some(cost) = s.energy_cost_of_revenues {
                assert!((s.energy_revenues - cost - s.energy_gross_profit).abs() < 1.5e6, "{}", s.date);
            }
            if let Some(t) = sources.iter().find(|t| t.date == s.date && t.p == s.p) {
                assert!((s.automotive_revenues + s.energy_revenues - t.total_revenues).abs() < 1.5e6, "{}", s.date);
            }
        }
    }
}

//! Constellation Energy's statements as it presents them, each line as
//! filed, in dollars, from its first 10-Q after the spin-off (2022): their
//! structs and each filing's generated together, by element (filed.rs,
//! filed_segments.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};
pub use super::filed_segments::SegmentRevenue;

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CEG") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CEG") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CEG") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for SegmentRevenue {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("CEG") }
    fn period(&self) -> Period { self.p }
}

impl crate::breakdown::Breakdown for SegmentRevenue {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by segment, the regions its power is sold in: the
    /// Mid-Atlantic, the Midwest, New York, ERCOT (Texas), the other power
    /// regions, and from 2026 Calpine's fleet; then the reconciling items
    /// (its natural gas business, its unrealized hedges, the rest). From
    /// the 2024 10-K to 2025's the page splits each segment's revenue into
    /// that from contracts with customers and other: the totals are their
    /// own fields, and the 10-Ks' "Other Power Regions" member is another.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let seg = |name, v| Line::new(Measure::Revenue, Axis::Segment, name, v);
        let mut out = vec![
            seg("Mid-Atlantic", self.revenue_mid_atlantic_total_operating_revenues.unwrap_or(self.revenue_mid_atlantic)),
            seg("Midwest", self.revenue_midwest_total_operating_revenues.unwrap_or(self.revenue_midwest)),
            seg("New York", self.revenue_new_york_total_operating_revenues.unwrap_or(self.revenue_new_york)),
            seg("ERCOT", self.revenue_ercot_total_operating_revenues.unwrap_or(self.revenue_ercot)),
        ];
        let other = self.revenue_other_power_regions_total_operating_revenues
            .or(self.revenue_other_power_regions160_total_operating_revenues)
            .or(self.revenue_other_power_regions)
            .or(self.revenue_other_power_regions160);
        if let Some(v) = other { out.push(seg("Other power regions", v)) }
        if let Some(v) = self.revenue_calpine { out.push(seg("Calpine", v)) }
        out.push(seg("Reconciling items", self.revenue_material_reconciling_items_total_operating_revenues
            .unwrap_or(self.revenue_material_reconciling_items)));
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

/// Its breakdowns, for its page: revenue by segment, each quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    crate::breakdown::series(super::filed_segments::segment_revenue())
}

#[cfg(test)]
mod tests {
    use crate::breakdown::{Axis, Breakdown};

    /// Every quarter from the 2024 10-K its segments and reconciling items
    /// add to its revenue, which is the Corporation's income statement's.
    #[test]
    fn segments_add_up() {
        let all = super::super::filed_segments::segment_revenue();
        assert!(all.len() >= 8, "{}", all.len());
        let incomes = super::super::filed::income_statements();
        for r in all {
            let lines: Vec<_> = r.lines().into_iter().filter(|l| l.axis == Axis::Segment).collect();
            assert!(lines.len() >= 6, "{}: {} lines", r.date, lines.len());
            let sum: f64 = lines.iter().map(|l| l.value).sum();
            assert!((sum - r.revenue).abs() <= 3_000_000.0, "{}: {sum} against {}", r.date, r.revenue);
            let i = incomes.iter().find(|i| i.date == r.date && i.p == r.p).expect("its income statement");
            assert_eq!(i.revenue, r.revenue, "{}", r.date);
        }
    }
}

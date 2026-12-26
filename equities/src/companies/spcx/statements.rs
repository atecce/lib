//! Its statements as it presents them, each line as filed, in dollars:
//! their structs and each filing's generated together, by element
//! (filed.rs, perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("SPCX") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("SPCX") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("SPCX") }
    fn period(&self) -> Period { self.p }
}

pub use super::filed::RevenueBySegment;

impl crate::Statement for RevenueBySegment {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("SPCX") }
    fn period(&self) -> Period { self.p }
}

/// Its third segment's revenue under either of the names it has filed it
/// under.
pub trait ThirdSegment {
    /// Its third segment, "AI" in its first 10-Q and "SI" since (the same
    /// lines: advertising, and AI solutions and infrastructure).
    fn si(&self) -> f64;
    fn si_solutions_and_infrastructure(&self) -> f64;
}

impl ThirdSegment for RevenueBySegment {
    fn si(&self) -> f64 { self.revenue_si.or(self.revenue_ai).unwrap_or(0.0) }
    fn si_solutions_and_infrastructure(&self) -> f64 {
        self.revenue_si_solutions_and_infrastructure.or(self.revenue_ai_solutions_and_infrastructure).unwrap_or(0.0)
    }
}

impl crate::breakdown::Breakdown for RevenueBySegment {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by segment (Space, Connectivity, SI) and by line within
    /// them: launch services and development; Starlink's consumers, and its
    /// enterprises and governments; advertising (X's), and AI solutions and
    /// infrastructure.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let seg = |name, v| Line::new(Measure::Revenue, Axis::Segment, name, v);
        let line = |name, v| Line::new(Measure::Revenue, Axis::Product, name, v);
        vec![
            seg("Space", self.revenue_space),
            seg("Connectivity", self.revenue_connectivity),
            seg("SI (AI)", self.si()),
            line("Launch services", self.revenue_launch_services),
            line("Launch & development", self.revenue_launch_and_development),
            line("Starlink consumer", self.revenue_consumer),
            line("Starlink enterprise & government", self.revenue_enterprise_and_government),
            line("Advertising", self.revenue_advertising),
            line("AI solutions & infrastructure", self.si_solutions_and_infrastructure()),
        ]
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

/// Its breakdowns, for its page: revenue by segment and by line, each quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    crate::breakdown::series(super::filed::revenue_by_segment())
}

#[cfg(test)]
mod breakdown_tests {
    use crate::breakdown::{Axis, Breakdown};

    /// Each quarter its segments, and its lines, add to its revenue.
    #[test]
    fn segments_and_lines_add_up() {
        for r in super::super::filed::revenue_by_segment() {
            for axis in [Axis::Segment, Axis::Product] {
                let sum: f64 = r.lines().iter().filter(|l| l.axis == axis).map(|l| l.value).sum();
                assert!((sum - r.revenue).abs() <= 1_000_000.0, "{} {:?}: {sum} against {}", r.date, axis, r.revenue);
            }
        }
    }
}

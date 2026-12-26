//! GE Vernova's statements as it presents them, each line as filed, in
//! dollars, from its first 10-Q (2024): their structs and each filing's
//! generated together, by element (filed.rs, perl/elemental.pl); here,
//! what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GEV") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GEV") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GEV") }
    fn period(&self) -> Period { self.p }
}

pub use super::filed::SegmentRevenue;

impl crate::Statement for SegmentRevenue {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("GEV") }
    fn period(&self) -> Period { self.p }
}

impl crate::breakdown::Breakdown for SegmentRevenue {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by segment (Power, Wind, Electrification) and by the
    /// business units within them, each with corporate revenue less the
    /// sales between segments, so either adds to the total. The units as
    /// each filing names them: Steam Power and LM Wind Power through 2025,
    /// not in 2026's filings; Electrification's four of 2024 (Grid
    /// Solutions the largest) regrouped into four others in 2026.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let seg = |name, v| Line::new(Measure::Revenue, Axis::Segment, name, v);
        let unit = |name, v| Line::new(Measure::Revenue, Axis::Product, name, v);
        let corporate = self.revenue - self.revenue_operating_segments_excluding_intersegment_elimination;
        let mut out = vec![
            seg("Power", self.revenue_power),
            seg("Wind", self.revenue_wind),
            seg("Electrification", self.revenue_electrification),
            seg("Corporate and eliminations", corporate),
            unit("Gas Power", self.revenue_gas_power),
            unit("Nuclear Power", self.revenue_nuclear_power),
            unit("Hydro Power", self.revenue_hydro_power),
            unit("Onshore Wind", self.revenue_onshore_wind),
            unit("Offshore Wind", self.revenue_offshore_wind),
        ];
        for (name, v) in [
            ("Steam Power", self.revenue_steam_power),
            ("LM Wind Power", self.revenue_lm_wind_power),
            ("Grid Solutions", self.revenue_grid_solutions),
            ("Power Conversion", self.revenue_power_conversion),
            ("Electrification Software", self.revenue_electrification_software),
            ("Solar & Storage Solutions", self.revenue_solar_amp_storage_solutions),
            ("Power Transmission", self.revenue_power_transmission),
            ("Grid Systems Integration", self.revenue_grid_systems_integration),
            ("Power Conversion & Storage", self.revenue_power_conversion_amp_storage),
            ("Grid Automation & Software", self.revenue_grid_automation_amp_software),
        ] {
            if let Some(v) = v { out.push(unit(name, v)) }
        }
        out.push(unit("Corporate and eliminations", corporate));
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

/// Its breakdowns, for its page: revenue by segment and by business unit,
/// each quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    crate::breakdown::series(super::filed::segment_revenue())
}

#[cfg(test)]
mod tests {
    use crate::breakdown::{Axis, Breakdown};

    /// Every quarter its segments, and its business units, add to its
    /// revenue (to the million it's filed in, a million per line rounded).
    #[test]
    fn segments_and_units_add_up() {
        let all = super::super::filed::segment_revenue();
        assert!(all.len() >= 11, "{}", all.len());
        for r in all {
            for axis in [Axis::Segment, Axis::Product] {
                let lines: Vec<_> = r.lines().into_iter().filter(|l| l.axis == axis).collect();
                let sum: f64 = lines.iter().map(|l| l.value).sum();
                let slack = 1_000_000.0 * lines.len() as f64;
                assert!((sum - r.revenue).abs() <= slack, "{} {:?}: {sum} against {}", r.date, axis, r.revenue);
            }
        }
    }
}

//! NVIDIA's revenue by market platform (its products), by region and by
//! reportable segment: each filing's tables as typed structs
//! (filed_breakdowns.rs, from revenue_by_market_platform.spec,
//! revenue_by_region.spec and revenue_by_segment.spec), each a
//! crate::breakdown::Breakdown.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

use super::filed_breakdowns as filed;

/// Revenue by market platform, as filed from fiscal 2016. The platforms
/// changed, so each is an Option: the data center (Datacenter to 2019),
/// with its parts in some years (compute and networking, fiscal 2024-25;
/// hyperscale and AI clouds, industrial and enterprise, from 2026, when
/// edge computing took gaming's, visualization's and automotive's place);
/// OEM and other ("OEM & IP" to 2019).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevenueByMarketPlatform {
    pub date: NaiveDate,
    pub p: Period,
    pub data_center: Option<f64>,
    pub compute: Option<f64>,
    pub networking: Option<f64>,
    pub hyperscale: Option<f64>,
    pub ai_clouds_industrial_and_enterprise: Option<f64>,
    pub gaming: Option<f64>,
    pub professional_visualization: Option<f64>,
    pub automotive: Option<f64>,
    pub oem_and_other: Option<f64>,
    pub edge_computing: Option<f64>,
    pub total_revenue: f64,
}

const DATA_CENTER: &str = "Data Center";

impl Breakdown for RevenueByMarketPlatform {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Product, name, v));
        let part = |name, v: Option<f64>| line(name, v).map(|l| l.within(DATA_CENTER));
        [
            line(DATA_CENTER, self.data_center),
            part("Compute", self.compute),
            part("Networking", self.networking),
            part("Hyperscale", self.hyperscale),
            part("AI Clouds, Industrial, & Enterprise", self.ai_clouds_industrial_and_enterprise),
            line("Gaming", self.gaming),
            line("Professional Visualization", self.professional_visualization),
            line("Automotive", self.automotive),
            line("OEM and Other", self.oem_and_other),
            line("Edge Computing", self.edge_computing),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Product).then_some(self.total_revenue)
    }
}

/// Revenue by region, where NVIDIA bills its customers, as filed: the
/// regions named changed over the years, so each is an Option but the
/// United States.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevenueByRegion {
    pub date: NaiveDate,
    pub p: Period,
    pub united_states: f64,
    pub other_americas: Option<f64>,
    pub taiwan: Option<f64>,
    /// China, including Hong Kong (so named since fiscal 2021).
    pub china: Option<f64>,
    pub singapore: Option<f64>,
    pub other_asia_pacific: Option<f64>,
    pub europe: Option<f64>,
    pub other_countries: Option<f64>,
    pub other: Option<f64>,
    pub total_revenue: f64,
}

impl Breakdown for RevenueByRegion {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Geography, name, v));
        [
            line("United States", Some(self.united_states)),
            line("Other Americas", self.other_americas),
            line("Taiwan", self.taiwan),
            line("China", self.china),
            line("Singapore", self.singapore),
            line("Other Asia Pacific", self.other_asia_pacific),
            line("Europe", self.europe),
            line("Other countries", self.other_countries),
            line("Other", self.other),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Geography).then_some(self.total_revenue)
    }
}

/// Revenue by reportable segment, as filed from fiscal 2023.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RevenueBySegment {
    pub date: NaiveDate,
    pub p: Period,
    pub compute_and_networking: f64,
    pub graphics: f64,
    pub total: f64,
}

impl Breakdown for RevenueBySegment {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        vec![
            Line::new(Measure::Revenue, Axis::Segment, "Compute & Networking", self.compute_and_networking),
            Line::new(Measure::Revenue, Axis::Segment, "Graphics", self.graphics),
        ]
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Segment).then_some(self.total)
    }
}

/// Its revenue by market platform, by region and by segment, each quarter,
/// as charts name them ("revenue:product=Data Center",
/// "revenue:geography=Taiwan", "revenue:segment=Graphics").
pub fn breakdowns() -> Vec<(String, Vec<(NaiveDate, f64)>)> {
    crate::breakdown::charted(&series())
}

/// Its breakdowns' lines, each quarter (breakdowns's, typed).
pub fn series() -> Vec<crate::breakdown::Series> {
    use crate::breakdown::series;
    let mut all = series(filed::revenue_by_market_platform());
    all.extend(series(filed::revenue_by_region()));
    all.extend(series(filed::revenue_by_segment()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breakdown::gaps;

    /// Its charts: revenue by product without the data center's parts,
    /// which have their own; the platforms it no longer reports left out.
    #[test]
    fn panels() {
        let panels = crate::breakdown::panels(&series());
        let titles: Vec<String> = panels.iter().map(|p| p.title()).collect();
        assert!(titles.contains(&"revenue by product, each quarter".to_string()), "{titles:?}");
        assert!(titles.contains(&"Data Center revenue by part, each quarter".to_string()), "{titles:?}");
        let products = panels.iter().find(|p| p.axis == Axis::Product && p.whole.is_none()).unwrap();
        assert_eq!(products.lines[0].name, "Data Center");
        assert!(!products.lines.iter().any(|l| l.name == "Compute" || l.name == "OEM & IP"));
    }

    /// Each table's lines add to its total, and the data center's parts to
    /// it; the three tables of a filing total the same revenue.
    #[test]
    fn each_table_adds_up() {
        let (platforms, regions, segments) = (filed::revenue_by_market_platform(), filed::revenue_by_region(), filed::revenue_by_segment());
        assert!(platforms.len() >= 44 && regions.len() >= 88 && segments.len() >= 17);
        let mut found = gaps(platforms, 1.5e6);
        found.extend(gaps(regions, 1.5e6));
        found.extend(gaps(segments, 1.5e6));
        assert!(found.is_empty(), "{}", found.join("\n"));
        for p in platforms {
            if let Some(r) = regions.iter().find(|r| r.date == p.date && r.p == p.p) {
                assert_eq!(p.total_revenue, r.total_revenue, "{}", p.date);
            }
            if let Some(s) = segments.iter().find(|s| s.date == p.date && s.p == p.p) {
                assert_eq!(p.total_revenue, s.total, "{}", p.date);
            }
        }
    }
}

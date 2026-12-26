//! Apple's net sales by category (its products and services) and by
//! reportable segment (its regions), and its segments' results: each
//! filing's tables as typed structs (filed_breakdowns.rs, from
//! net_sales_by_category.spec, net_sales_by_segment.spec,
//! segment_results.spec and segment_results_columns.spec), each a
//! crate::breakdown::Breakdown.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

use super::filed_breakdowns as filed;

/// Net sales by category, as filed: the products of some years only are
/// Options (iPod, iTunes, Accessories to fiscal 2014; Other Products to
/// 2018; Wearables, Home and Accessories, and Services, since).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetSalesByCategory {
    pub date: NaiveDate,
    pub p: Period,
    pub iphone: f64,
    pub mac: f64,
    pub ipad: f64,
    pub wearables_home_and_accessories: Option<f64>,
    pub services: Option<f64>,
    pub other_products: Option<f64>,
    pub ipod: Option<f64>,
    pub itunes_software_and_services: Option<f64>,
    pub accessories: Option<f64>,
    pub total_net_sales: f64,
}

impl Breakdown for NetSalesByCategory {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Product, name, v));
        [
            line("iPhone", Some(self.iphone)),
            line("Mac", Some(self.mac)),
            line("iPad", Some(self.ipad)),
            line("Wearables, Home and Accessories", self.wearables_home_and_accessories),
            line("Services", self.services),
            line("Other Products", self.other_products),
            line("iPod", self.ipod),
            line("iTunes, Software and Services", self.itunes_software_and_services),
            line("Accessories", self.accessories),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Product).then_some(self.total_net_sales)
    }
}

/// Net sales by reportable segment, Apple's regions, as filed (its retail
/// stores were a segment of their own to fiscal 2014).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetSalesBySegment {
    pub date: NaiveDate,
    pub p: Period,
    pub americas: f64,
    pub europe: f64,
    pub greater_china: f64,
    pub japan: f64,
    pub rest_of_asia_pacific: f64,
    pub retail: Option<f64>,
    pub total_net_sales: f64,
}

impl Breakdown for NetSalesBySegment {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Geography, name, v));
        [
            line("Americas", Some(self.americas)),
            line("Europe", Some(self.europe)),
            line("Greater China", Some(self.greater_china)),
            line("Japan", Some(self.japan)),
            line("Rest of Asia Pacific", Some(self.rest_of_asia_pacific)),
            line("Retail", self.retail),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Geography).then_some(self.total_net_sales)
    }
}

/// Net sales by reportable segment before Greater China was one (to fiscal
/// 2012), as filed: the Americas, Europe, Japan, Asia-Pacific (a segment
/// from fiscal 2009; before, in "other segments"), retail, and the other
/// segments (Asia-Pacific and FileMaker, to fiscal 2008).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetSalesBySegmentEarly {
    pub date: NaiveDate,
    pub p: Period,
    pub americas: f64,
    pub europe: f64,
    pub japan: f64,
    pub asia_pacific: Option<f64>,
    pub retail: Option<f64>,
    pub other_segments: Option<f64>,
    pub total_net_sales: f64,
}

impl Breakdown for NetSalesBySegmentEarly {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let line = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Geography, name, v));
        [
            line("Americas", Some(self.americas)),
            line("Europe", Some(self.europe)),
            line("Japan", Some(self.japan)),
            line("Asia-Pacific", self.asia_pacific),
            line("Retail", self.retail),
            line("Other segments", self.other_segments),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Geography).then_some(self.total_net_sales)
    }
}

/// Each segment's net sales and operating income, as filed. From its 2025
/// 10-K the table also gives the costs no segment bears (research and
/// development, general and administrative: "Corporate") and the totals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentResults {
    pub date: NaiveDate,
    pub p: Period,
    pub americas_net_sales: f64,
    pub americas_operating_income: f64,
    pub europe_net_sales: f64,
    pub europe_operating_income: f64,
    pub greater_china_net_sales: f64,
    pub greater_china_operating_income: f64,
    pub japan_net_sales: f64,
    pub japan_operating_income: f64,
    pub rest_of_asia_pacific_net_sales: f64,
    pub rest_of_asia_pacific_operating_income: f64,
    pub retail_net_sales: Option<f64>,
    pub retail_operating_income: Option<f64>,
    pub corporate_operating_income: Option<f64>,
    pub total_net_sales: Option<f64>,
    pub total_operating_income: Option<f64>,
}

impl Breakdown for SegmentResults {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    fn lines(&self) -> Vec<Line> {
        let sales = |name, v: Option<f64>| v.map(|v| Line::new(Measure::Revenue, Axis::Geography, name, v));
        let income = |name, v: Option<f64>| v.map(|v| Line::new(Measure::OperatingIncome, Axis::Geography, name, v));
        [
            sales("Americas", Some(self.americas_net_sales)),
            income("Americas", Some(self.americas_operating_income)),
            sales("Europe", Some(self.europe_net_sales)),
            income("Europe", Some(self.europe_operating_income)),
            sales("Greater China", Some(self.greater_china_net_sales)),
            income("Greater China", Some(self.greater_china_operating_income)),
            sales("Japan", Some(self.japan_net_sales)),
            income("Japan", Some(self.japan_operating_income)),
            sales("Rest of Asia Pacific", Some(self.rest_of_asia_pacific_net_sales)),
            income("Rest of Asia Pacific", Some(self.rest_of_asia_pacific_operating_income)),
            sales("Retail", self.retail_net_sales),
            income("Retail", self.retail_operating_income),
            income("Corporate", self.corporate_operating_income),
        ].into_iter().flatten().collect()
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        match (measure, axis) {
            (Measure::Revenue, Axis::Geography) => self.total_net_sales,
            (Measure::OperatingIncome, Axis::Geography) => self.total_operating_income,
            _ => None,
        }
    }
}

/// Each filing's segment results, oldest first: the table printed down
/// to 2025, across since.
pub fn segment_results() -> Vec<SegmentResults> {
    filed::segment_results_down().iter().chain(filed::segment_results_across()).copied().collect()
}

/// Its revenue by product and by region, and each region's operating
/// income, each quarter, as charts name them ("revenue:product=iPhone",
/// "revenue:geography=Americas", "income:geography=Americas"). A region's
/// net sales are net sales by segment's (the segments' results print them
/// again).
pub fn breakdowns() -> Vec<(String, Vec<(NaiveDate, f64)>)> {
    crate::breakdown::charted(&series())
}

/// Its breakdowns' lines, each quarter (breakdowns's, typed).
pub fn series() -> Vec<crate::breakdown::Series> {
    use crate::breakdown::series;
    let mut all = series(filed::net_sales_by_category());
    all.extend(series(filed::net_sales_by_segment()));
    all.extend(series(&segment_results()).into_iter().filter(|s| s.measure == Measure::OperatingIncome));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breakdown::gaps;

    /// Each table's lines add to its totals, a million (its rounding) a
    /// line aside.
    #[test]
    fn each_table_adds_up() {
        assert!(filed::net_sales_by_category().len() >= 56);
        assert!(filed::net_sales_by_segment().len() >= 56);
        assert!(segment_results().len() >= 56);
        let mut found = gaps(filed::net_sales_by_category(), 5e6);
        found.extend(gaps(filed::net_sales_by_segment(), 5e6));
        found.extend(gaps(&segment_results(), 5e6));
        assert!(found.is_empty(), "{}", found.join("\n"));
    }

    /// A filing's three tables are one period's: each region's net sales
    /// in its segments' results are its net sales by segment, and both
    /// tables' totals are net sales by category's.
    #[test]
    fn the_tables_agree() {
        let by_segment = filed::net_sales_by_segment();
        let mut compared = 0;
        for r in segment_results() {
            let Some(s) = by_segment.iter().find(|s| s.date == r.date && s.p == r.p) else { continue };
            assert_eq!(r.americas_net_sales, s.americas, "{}", r.date);
            assert_eq!(r.greater_china_net_sales, s.greater_china, "{}", r.date);
            assert_eq!(r.retail_net_sales, s.retail, "{}", r.date);
            compared += 1;
        }
        assert!(compared >= 56, "{compared}");
        for c in filed::net_sales_by_category() {
            let s = by_segment.iter().find(|s| s.date == c.date && s.p == c.p).expect("net sales by segment");
            assert_eq!(c.total_net_sales, s.total_net_sales, "{}", c.date);
        }
    }

    /// The segments before Greater China add to the total net sales in
    /// every filing, and fiscal 2008 and 2012 are as filed.
    #[test]
    fn segments_before_greater_china() {
        let all = super::super::filed_breakdowns_early::net_sales_by_segment_early();
        assert!(all.len() >= 38, "{}", all.len());
        for s in all {
            let sum: f64 = s.lines().iter().map(|l| l.value).sum();
            assert!((sum - s.total_net_sales).abs() <= 2.5e6, "{}: {sum} vs {}", s.date, s.total_net_sales);
        }
        let at = |y, m, d| all.iter().find(|s| s.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        let fy08 = at(2008, 9, 27);
        assert_eq!((fy08.americas, fy08.europe, fy08.japan, fy08.asia_pacific, fy08.retail, fy08.other_segments, fy08.total_net_sales),
                   (14_573e6, 7_622e6, 1_509e6, None, Some(6_315e6), Some(2_460e6), 32_479e6));
        let fy12 = at(2012, 9, 29);
        assert_eq!((fy12.americas, fy12.europe, fy12.japan, fy12.asia_pacific, fy12.retail, fy12.other_segments, fy12.total_net_sales),
                   (57_512e6, 36_323e6, 10_571e6, Some(33_274e6), Some(18_828e6), None, 156_508e6));
    }
}

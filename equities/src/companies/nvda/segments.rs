//! NVIDIA's segment results with depreciation, as its segment note prints
//! them to fiscal 2020 (segment_depreciation.spec, generated into
//! filed_segment_depreciation.rs): revenue, depreciation and amortization,
//! and operating income, for its GPU segment (always the table's first
//! column) and the whole (always its last). The segments between changed
//! (PSB, MCP and CPB to fiscal 2010; Tegra Processor from fiscal 2011), so
//! only the two that stayed are typed.

use chrono::NaiveDate;
use crate::Period;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentDepreciation {
    pub date: NaiveDate,
    pub p: Period,
    pub gpu_revenue: f64,
    pub gpu_depreciation: f64,
    pub gpu_operating_income: f64,
    pub revenue: f64,
    pub depreciation: f64,
    pub operating_income: f64,
}

impl SegmentDepreciation {
    /// Whether the GPU segment is a part of the whole: its revenue and
    /// depreciation no more than the total's.
    pub fn plausible(&self) -> bool {
        self.gpu_revenue <= self.revenue + 1.0 && self.gpu_depreciation <= self.depreciation + 1.0 && self.revenue > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every filing's GPU segment is a part of the whole, and fiscal 2019
    /// and 2010 are as filed: GPU revenue $10,175m, depreciation $197m,
    /// operating income $4,443m of $11,716m, $262m, $3,804m; fiscal 2010
    /// (in thousands) $1,764,684k, $60,102k, $1,456k of $3,326,445k,
    /// $196,679k, $(98,945)k.
    #[test]
    fn gpu_and_the_whole() {
        let all = super::super::filed_segment_depreciation::segment_depreciation();
        assert!(all.len() >= 50, "{}", all.len());
        assert!(all.iter().all(|s| s.plausible()), "{:?}", all.iter().filter(|s| !s.plausible()).map(|s| s.date).collect::<Vec<_>>());
        let at = |y, m, d| all.iter().find(|s| s.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        let fy19 = at(2019, 1, 27);
        assert_eq!((fy19.p, fy19.gpu_revenue, fy19.gpu_depreciation, fy19.gpu_operating_income, fy19.revenue, fy19.depreciation, fy19.operating_income),
                   (Period::TwelveMonths, 10_175e6, 197e6, 4_443e6, 11_716e6, 262e6, 3_804e6));
        let fy10 = at(2010, 1, 31);
        assert_eq!((fy10.gpu_revenue, fy10.gpu_depreciation, fy10.gpu_operating_income, fy10.revenue, fy10.depreciation, fy10.operating_income),
                   (1_764_684e3, 60_102e3, 1_456e3, 3_326_445e3, 196_679e3, -98_945e3));
    }
}

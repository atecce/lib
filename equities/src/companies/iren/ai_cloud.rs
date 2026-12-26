//! IREN's AI cloud as its results releases state it, fiscal 2026 on (after
//! its monthly updates stopped): annualized run-rate revenue (ARR: GPU hourly
//! pricing for commissioned GPUs under contract, times 8,760 hours),
//! contracted and operating, its targets, and its pricing per IT megawatt.
//! Its own figures, quoted; targets are its, not facts.
//!
//! What they say about electricity: at its power cost (about 4 cents a kWh;
//! energy.rs), a megawatt drawn all year costs about $0.35m, against $20m to
//! $40m of revenue per IT megawatt (`power_share`): 1-2%. For its Bitcoin
//! mining, electricity was nearly all of its cost of revenue; serving AI,
//! the price of power matters little and access to megawatts a great deal.

use chrono::NaiveDate;

/// A release's statement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stated {
    pub date: NaiveDate,
    pub release: &'static str,
    /// ARR under contract and operating ($bn), where it states them.
    pub contracted_arr_bn: Option<f64>,
    pub operating_arr_bn: Option<f64>,
    /// Its ARR target ($bn), and when.
    pub target_arr_bn: Option<f64>,
    pub target_by: Option<&'static str>,
    /// Revenue per IT megawatt a year on its recent contracts ($m), the
    /// range it states.
    pub revenue_per_it_mw_m: Option<(f64, f64)>,
}

const fn d(y: i32, m: u32, day: u32) -> NaiveDate { match NaiveDate::from_ymd_opt(y, m, day) { Some(x) => x, None => panic!() } }

/// Every release read, oldest first.
pub static STATED: &[Stated] = &[
    Stated { date: d(2026, 2, 5), release: "IREN Reports Q2 FY26 Results (8-K, 2026-02-05)", contracted_arr_bn: None, operating_arr_bn: None,
             target_arr_bn: Some(3.4), target_by: Some("end of 2026 (140k GPUs)"), revenue_per_it_mw_m: None },
    Stated { date: d(2026, 5, 7), release: "IREN Reports Q3 FY26 Results (8-K, 2026-05-07)", contracted_arr_bn: Some(3.1), operating_arr_bn: None,
             target_arr_bn: Some(3.7), target_by: Some("end of 2026"), revenue_per_it_mw_m: None },
    Stated { date: d(2026, 8, 27), release: "IREN Reports FY26 Results (8-K, 2026-08-27)", contracted_arr_bn: Some(4.0), operating_arr_bn: Some(1.0),
             target_arr_bn: None, target_by: None, revenue_per_it_mw_m: Some((20.0, 25.0)) },
    Stated { date: d(2026, 11, 5), release: "IREN Reports Q1 FY27 Results (8-K, 2026-11-05)", contracted_arr_bn: Some(4.0), operating_arr_bn: Some(1.0),
             target_arr_bn: Some(4.0), target_by: Some("January 2027"), revenue_per_it_mw_m: Some((22.0, 40.0)) },
];

/// Electricity's share of AI cloud revenue per megawatt: a megawatt drawn
/// all year at `cents_per_kwh`, over `revenue_per_mw_m` ($m a year).
pub fn power_share(cents_per_kwh: f64, revenue_per_mw_m: f64) -> f64 {
    let cost = 8760.0 * 1000.0 * cents_per_kwh / 100.0;
    cost / (revenue_per_mw_m * 1e6)
}

#[cfg(test)]
mod tests {
    /// At 4 cents a kWh a megawatt-year is $350,400; against $22m of revenue
    /// a megawatt, 1.6%.
    #[test]
    fn power_is_a_sliver_of_ai_revenue() {
        let s = super::power_share(4.0, 22.0);
        assert!((s - 0.0159).abs() < 0.0001, "{s}");
        assert!(super::STATED.windows(2).all(|w| w[0].date < w[1].date));
    }
}

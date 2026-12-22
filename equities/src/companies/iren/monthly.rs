//! IREN's monthly investor updates (its 6-Ks' and 8-Ks' 99 exhibits, from
//! 2022 until it reported quarterly in mid-2025), each month's operating
//! figures and its data centers as reported. Generated: regenerate rather
//! than edit (perl/iren_monthly.pl).

/// A month's operating figures, as its update reports them (None where it
/// doesn't).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Month {
    /// The month (its first day).
    pub month: chrono::NaiveDate,
    /// Average operating hashrate (EH/s): what ran, after curtailment.
    pub operating_ehs: Option<f64>,
    /// Installed hashrate at month end (EH/s), and its efficiency (J/TH).
    pub installed_ehs: Option<f64>,
    pub j_per_th: Option<f64>,
    /// Bitcoin mined.
    pub btc_mined: Option<f64>,
    /// Bitcoin mining's revenue and net electricity costs (millions of US
    /// dollars; net of demand response credits).
    pub mining_revenue_m: Option<f64>,
    pub mining_electricity_m: Option<f64>,
    /// AI cloud services' revenue and electricity costs (millions).
    pub ai_revenue_m: Option<f64>,
    pub ai_electricity_m: Option<f64>,
    /// The Childress, Texas power price (US cents per kWh).
    pub childress_c_kwh: Option<f64>,
    /// Energy used, as the update reports it ("Renewable energy usage",
    /// average MW over the month).
    pub usage_mw: Option<f64>,
    /// Data center capacity operating at month end (MW).
    pub mw_operating: Option<f64>,
    /// GPUs for AI cloud services.
    pub gpus: Option<f64>,
}

/// A data center as a month's update lists it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub month: chrono::NaiveDate,
    pub site: &'static str,
    pub region: &'static str,
    pub country: &'static str,
    pub mw: Option<f64>,
    pub ehs: Option<f64>,
    pub status: Option<&'static str>,
}

/// Every month reported, oldest first.
pub fn months() -> &'static [Month] {
    static ALL: std::sync::LazyLock<Vec<Month>> = std::sync::LazyLock::new(|| vec![
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 2, 1).unwrap(), operating_ehs: Some(0.844_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(110_f64), mining_revenue_m: Some(4.495_f64), mining_electricity_m: Some(0.895_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: None, mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 3, 1).unwrap(), operating_ehs: Some(0.85_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(121_f64), mining_revenue_m: Some(5.136_f64), mining_electricity_m: Some(1.029_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: None, mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 4, 1).unwrap(), operating_ehs: Some(1.038_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(137_f64), mining_revenue_m: Some(5.434_f64), mining_electricity_m: Some(1.205_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: None, mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 5, 1).unwrap(), operating_ehs: Some(1.165_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(151_f64), mining_revenue_m: Some(4.868_f64), mining_electricity_m: Some(1.411_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: None, mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 6, 1).unwrap(), operating_ehs: Some(1.164_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(148_f64), mining_revenue_m: Some(3.546_f64), mining_electricity_m: Some(1.315_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(36_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 7, 1).unwrap(), operating_ehs: Some(1.117_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(154_f64), mining_revenue_m: Some(3.358_f64), mining_electricity_m: Some(1.36_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(36_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 8, 1).unwrap(), operating_ehs: Some(2.204_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(301_f64), mining_revenue_m: Some(6.629_f64), mining_electricity_m: Some(2.436_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(69_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 9, 1).unwrap(), operating_ehs: Some(2.729_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(325_f64), mining_revenue_m: Some(6.224_f64), mining_electricity_m: Some(2.829_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(85_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 10, 1).unwrap(), operating_ehs: Some(3.903_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(448_f64), mining_revenue_m: Some(8.785_f64), mining_electricity_m: Some(4.172_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(123_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 11, 1).unwrap(), operating_ehs: Some(1.445_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(151_f64), mining_revenue_m: Some(2.871_f64), mining_electricity_m: Some(1.905_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(46_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2022, 12, 1).unwrap(), operating_ehs: Some(1.086_f64), installed_ehs: Some(2.0_f64), j_per_th: None, btc_mined: Some(123_f64), mining_revenue_m: Some(2.089_f64), mining_electricity_m: Some(1.505_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(35_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(), operating_ehs: Some(1.575_f64), installed_ehs: Some(2.0_f64), j_per_th: None, btc_mined: Some(172_f64), mining_revenue_m: Some(3.464_f64), mining_electricity_m: Some(1.931_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(49_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 2, 1).unwrap(), operating_ehs: Some(1.73_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(156_f64), mining_revenue_m: Some(3.539_f64), mining_electricity_m: Some(1.869_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(54_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 3, 1).unwrap(), operating_ehs: Some(1.912_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(173_f64), mining_revenue_m: Some(4.324_f64), mining_electricity_m: Some(2.172_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(59_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(), operating_ehs: Some(3.965_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(319_f64), mining_revenue_m: Some(9.037_f64), mining_electricity_m: Some(4.184_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(119_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 5, 1).unwrap(), operating_ehs: Some(5.51_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(508_f64), mining_revenue_m: Some(13.526_f64), mining_electricity_m: Some(6.056_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(167_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(), operating_ehs: Some(5.587_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(428_f64), mining_revenue_m: Some(11.653_f64), mining_electricity_m: Some(5.572_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(169_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(), operating_ehs: Some(5.562_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(423_f64), mining_revenue_m: Some(12.66_f64), mining_electricity_m: Some(6.552_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(170_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 8, 1).unwrap(), operating_ehs: Some(5.493_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(410_f64), mining_revenue_m: Some(11.459_f64), mining_electricity_m: Some(4.342_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(168_f64), mw_operating: None, gpus: Some(248_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 9, 1).unwrap(), operating_ehs: Some(5.554_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(390_f64), mining_revenue_m: Some(10.278_f64), mining_electricity_m: Some(5.354_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(168_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(), operating_ehs: Some(5.571_f64), installed_ehs: None, j_per_th: Some(17.5_f64), btc_mined: Some(376_f64), mining_revenue_m: Some(11.159_f64), mining_electricity_m: Some(5.868_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(166_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 11, 1).unwrap(), operating_ehs: Some(5.551_f64), installed_ehs: None, j_per_th: Some(19_f64), btc_mined: Some(369_f64), mining_revenue_m: Some(13.714_f64), mining_electricity_m: Some(5.73_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(164_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(), operating_ehs: Some(5.576_f64), installed_ehs: None, j_per_th: Some(29.5_f64), btc_mined: Some(399_f64), mining_revenue_m: Some(17.174_f64), mining_electricity_m: Some(5.926_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(161_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(), operating_ehs: Some(5.642_f64), installed_ehs: None, j_per_th: Some(24.8_f64), btc_mined: Some(341_f64), mining_revenue_m: Some(14.466_f64), mining_electricity_m: Some(6.376_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(163_f64), mw_operating: None, gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(), operating_ehs: Some(6.299_f64), installed_ehs: Some(7_f64), j_per_th: None, btc_mined: Some(310_f64), mining_revenue_m: Some(15.212_f64), mining_electricity_m: Some(6.241_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(161_f64), mw_operating: None, gpus: Some(816_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), operating_ehs: Some(7.107_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(353_f64), mining_revenue_m: Some(23.705_f64), mining_electricity_m: Some(7.172_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(163_f64), mw_operating: Some(220_f64), gpus: None },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), operating_ehs: Some(8.238_f64), installed_ehs: None, j_per_th: None, btc_mined: Some(358_f64), mining_revenue_m: Some(23.691_f64), mining_electricity_m: Some(7.002_f64), ai_revenue_m: None, ai_electricity_m: None, childress_c_kwh: None, usage_mw: Some(174_f64), mw_operating: Some(245_f64), gpus: Some(816_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), operating_ehs: Some(9.414_f64), installed_ehs: None, j_per_th: Some(15_f64), btc_mined: Some(230_f64), mining_revenue_m: Some(15.079_f64), mining_electricity_m: Some(8.167_f64), ai_revenue_m: Some(0.892_f64), ai_electricity_m: Some(0.016_f64), childress_c_kwh: None, usage_mw: Some(246_f64), mw_operating: Some(260_f64), gpus: Some(816_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), operating_ehs: Some(9.316_f64), installed_ehs: None, j_per_th: Some(16_f64), btc_mined: Some(233_f64), mining_revenue_m: Some(15.49_f64), mining_electricity_m: Some(9.183_f64), ai_revenue_m: Some(1.078_f64), ai_electricity_m: Some(0.02_f64), childress_c_kwh: None, usage_mw: Some(246_f64), mw_operating: Some(260_f64), gpus: Some(816_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), operating_ehs: Some(9.008_f64), installed_ehs: Some(10.5_f64), j_per_th: Some(24_f64), btc_mined: Some(222_f64), mining_revenue_m: Some(13.592_f64), mining_electricity_m: Some(13.674_f64), ai_revenue_m: Some(1.266_f64), ai_electricity_m: Some(0.019_f64), childress_c_kwh: None, usage_mw: Some(241_f64), mw_operating: Some(260_f64), gpus: Some(816_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), operating_ehs: Some(10.94_f64), installed_ehs: Some(16_f64), j_per_th: Some(18_f64), btc_mined: Some(245_f64), mining_revenue_m: Some(14.985_f64), mining_electricity_m: Some(7.341_f64), ai_revenue_m: Some(1.29_f64), ai_electricity_m: Some(0.02_f64), childress_c_kwh: None, usage_mw: Some(246_f64), mw_operating: Some(300_f64), gpus: Some(816_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), operating_ehs: Some(16.5_f64), installed_ehs: Some(21_f64), j_per_th: Some(16_f64), btc_mined: Some(347_f64), mining_revenue_m: None, mining_electricity_m: None, ai_revenue_m: Some(0.685_f64), ai_electricity_m: Some(0.012_f64), childress_c_kwh: Some(3.5_f64), usage_mw: Some(290_f64), mw_operating: Some(360_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), operating_ehs: Some(19.9_f64), installed_ehs: Some(21_f64), j_per_th: Some(16_f64), btc_mined: Some(439_f64), mining_revenue_m: Some(28.2_f64), mining_electricity_m: Some(9.1_f64), ai_revenue_m: Some(1_f64), ai_electricity_m: Some(0.03_f64), childress_c_kwh: Some(3.5_f64), usage_mw: None, mw_operating: None, gpus: Some(1080_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), operating_ehs: Some(19.7_f64), installed_ehs: Some(28_f64), j_per_th: Some(15_f64), btc_mined: Some(379_f64), mining_revenue_m: Some(32.6_f64), mining_electricity_m: Some(8.6_f64), ai_revenue_m: Some(0.9_f64), ai_electricity_m: Some(0.03_f64), childress_c_kwh: Some(2.96_f64), usage_mw: None, mw_operating: Some(460_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), operating_ehs: Some(28.1_f64), installed_ehs: Some(31_f64), j_per_th: Some(15_f64), btc_mined: Some(529_f64), mining_revenue_m: Some(52.1_f64), mining_electricity_m: Some(12.1_f64), ai_revenue_m: Some(0.8_f64), ai_electricity_m: Some(0.02_f64), childress_c_kwh: Some(2.8_f64), usage_mw: None, mw_operating: Some(510_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(), operating_ehs: Some(29_f64), installed_ehs: Some(31_f64), j_per_th: None, btc_mined: Some(521_f64), mining_revenue_m: Some(52_f64), mining_electricity_m: Some(12.9_f64), ai_revenue_m: Some(0.8_f64), ai_electricity_m: Some(0.04_f64), childress_c_kwh: Some(3.6_f64), usage_mw: None, mw_operating: Some(510_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2025, 2, 1).unwrap(), operating_ehs: Some(28.7_f64), installed_ehs: Some(31_f64), j_per_th: None, btc_mined: Some(459_f64), mining_revenue_m: Some(43.9_f64), mining_electricity_m: Some(13_f64), ai_revenue_m: Some(1.2_f64), ai_electricity_m: Some(0.04_f64), childress_c_kwh: None, usage_mw: None, mw_operating: Some(510_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(), operating_ehs: Some(30.3_f64), installed_ehs: Some(37_f64), j_per_th: None, btc_mined: Some(533_f64), mining_revenue_m: Some(45.3_f64), mining_electricity_m: Some(10.9_f64), ai_revenue_m: Some(1.6_f64), ai_electricity_m: Some(0.05_f64), childress_c_kwh: Some(2.5_f64), usage_mw: None, mw_operating: Some(660_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), operating_ehs: Some(36.6_f64), installed_ehs: Some(40_f64), j_per_th: Some(15_f64), btc_mined: Some(579_f64), mining_revenue_m: Some(50.1_f64), mining_electricity_m: Some(14.1_f64), ai_revenue_m: Some(2_f64), ai_electricity_m: Some(0.04_f64), childress_c_kwh: Some(2.9_f64), usage_mw: None, mw_operating: Some(660_f64), gpus: Some(1896_f64) },
        Month { month: chrono::NaiveDate::from_ymd_opt(2025, 5, 1).unwrap(), operating_ehs: Some(38.4_f64), installed_ehs: Some(41_f64), j_per_th: None, btc_mined: Some(627_f64), mining_revenue_m: Some(64.7_f64), mining_electricity_m: Some(16.9_f64), ai_revenue_m: Some(2.2_f64), ai_electricity_m: Some(0.03_f64), childress_c_kwh: None, usage_mw: None, mw_operating: Some(660_f64), gpus: Some(1896_f64) },
    ]);
    &ALL
}

/// Each month's data centers, oldest month first.
pub fn sites() -> &'static [Site] {
    static ALL: std::sync::LazyLock<Vec<Site>> = std::sync::LazyLock::new(|| vec![
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(0.8_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(2.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(60_f64), ehs: Some(2.0_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(40_f64), ehs: Some(3.0_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(0.9_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(2.8_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(60_f64), ehs: Some(2.7_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(40_f64), ehs: Some(2.0_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(0.9_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(2.7_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(85_f64), ehs: Some(4.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(15_f64), ehs: Some(0.6_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(0.9_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(2.7_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(100_f64), ehs: Some(4.8_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap(), site: "Miners secured Childress Phase 2", region: "Texas", country: "USA", mw: Some(100_f64), ehs: Some(6_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(0.9_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(2.7_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(100_f64), ehs: Some(4.8_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(), site: "Miners secured Childress Phase 2", region: "Texas", country: "USA", mw: Some(100_f64), ehs: Some(6_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(1.0_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(2.9_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(1.8_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), site: "Childress Phase 1", region: "Texas", country: "USA", mw: Some(100_f64), ehs: Some(4.8_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 7, 1).unwrap(), site: "Miners secured Childress Phase 2", region: "Texas", country: "USA", mw: Some(100_f64), ehs: Some(6_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(1.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(4.3_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(3.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), site: "Childress", region: "Texas", country: "USA", mw: Some(140_f64), ehs: Some(7.3_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 8, 1).unwrap(), site: "In progress Childress Phase 2", region: "Texas", country: "USA", mw: Some(60_f64), ehs: Some(2.2_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(5.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(3.0_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Childress", region: "Texas", country: "USA", mw: Some(200_f64), ehs: Some(11.1_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Childress Phase 3", region: "Texas", country: "USA", mw: Some(150_f64), ehs: Some(10_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Childress Phase 4 - 5", region: "Texas", country: "USA", mw: Some(300_f64), ehs: Some(20_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(), site: "Childress Phase 6", region: "Texas", country: "USA", mw: Some(100_f64), ehs: None, status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(5.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(3.0_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Childress", region: "Texas", country: "USA", mw: Some(200_f64), ehs: Some(11.1_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Childress Phase 3", region: "Texas", country: "USA", mw: Some(150_f64), ehs: Some(10_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Childress Phase 4 - 5", region: "Texas", country: "USA", mw: Some(300_f64), ehs: Some(20_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 10, 1).unwrap(), site: "Childress Phase 6", region: "Texas", country: "USA", mw: Some(100_f64), ehs: None, status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(5.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(3.0_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Childress", region: "Texas", country: "USA", mw: Some(300_f64), ehs: Some(17.9_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Childress Phase 3", region: "Texas", country: "USA", mw: Some(50_f64), ehs: Some(3_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Childress Phase 4 - 5", region: "Texas", country: "USA", mw: Some(300_f64), ehs: Some(20_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(), site: "Childress Phase 6", region: "Texas", country: "USA", mw: Some(100_f64), ehs: None, status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), site: "Canal Flats", region: "BC", country: "Canada", mw: Some(30_f64), ehs: Some(1.6_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), site: "Mackenzie", region: "BC", country: "Canada", mw: Some(80_f64), ehs: Some(5.2_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), site: "Prince George", region: "BC", country: "Canada", mw: Some(50_f64), ehs: Some(3.0_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), site: "Childress", region: "Texas", country: "USA", mw: Some(350_f64), ehs: Some(21.1_f64), status: Some("Operating") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), site: "Childress Phase 4 - 5", region: "Texas", country: "USA", mw: Some(300_f64), ehs: Some(19_f64), status: Some("Under construction") },
        Site { month: chrono::NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(), site: "Childress Phase 6", region: "Texas", country: "USA", mw: Some(100_f64), ehs: None, status: Some("Under construction") },
    ]);
    &ALL
}

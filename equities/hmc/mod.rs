//! Honda Motor (HMC in New York, 7267.T in Tokyo): its "non-financial
//! services businesses" and its "finance subsidiaries" (Honda Financial
//! Services), as Honda splits them.
//!
//! The split isn't in the 20-F, nor in the results on EDGAR: it is in the
//! "Consolidated Financial Summary" Honda publishes with each year's
//! results on its investor relations site (global.honda, PDFs), unaudited:
//! statements of financial position and of cash flows by business, with
//! reconciling items. Profit before income taxes is the last line split,
//! in the cash flow statements, so Honda's earnings by business here are
//! before tax. Each summary gives two year ends:
//!
//! | Summary | Year ends |
//! |---|---|
//! | April 27, 2018 (FY201803_4Q_financial_reference_e.pdf) | March 2017, 2018 |
//! | May 8, 2019 (FY201903) | 2018, 2019 |
//! | May 14, 2021 (FY202103) | 2020, 2021 |
//! | May 13, 2022 (FY202303_4Q_financial_release_e_1.pdf, so named) | 2021, 2022 |
//! | May 10, 2024 (FY202403) | 2023, 2024 |
//! | May 14, 2026 (FYE202603_4Q_financial_reference_e_1.pdf) | 2025, 2026 |
//!
//! Each year end from the later summary where two give it (they agree).
//! IFRS throughout. Debt is the financing liabilities, current and
//! non-current.

use crate::captive::YearByBusiness;
use crate::captive::year_by_business_march as year;

/// Who this company is with each regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(715153)];

/// Millions of yen: (assets, liabilities, debt, profit before income
/// taxes) for each business, and the reconciling items' (assets,
/// liabilities, profit before income taxes).
pub const BY_BUSINESS: [YearByBusiness; 10] = [
    year(2017, (10_161_936.0, 3_927_244.0, 477_638.0, 828_955.0), (9_437_044.0, 7_823_402.0, 6_484_586.0, 178_031.0), (-640_857.0, -362_149.0, 0.0)),
    year(2018, (10_504_151.0, 3_953_407.0, 472_048.0, 898_436.0), (9_409_243.0, 7_456_551.0, 6_460_540.0, 216_537.0), (-564_230.0, -294_889.0, 0.0)),
    year(2019, (10_717_320.0, 3_990_064.0, 437_925.0, 736_256.0), (10_236_066.0, 8_120_554.0, 6_995_679.0, 243_119.0), (-534_264.0, -257_286.0, 0.0)),
    year(2020, (10_697_804.0, 4_248_281.0, 532_013.0, 646_088.0), (10_282_136.0, 8_181_394.0, 7_002_468.0, 213_509.0), (-518_475.0, -254_233.0, -69_679.0)),
    year(2021, (11_529_430.0, 4_230_245.0, 480_007.0, 622_674.0), (10_832_645.0, 8_481_843.0, 7_248_222.0, 357_310.0), (-441_045.0, -163_897.0, -65_931.0)),
    year(2022, (13_093_118.0, 4_654_049.0, 836_810.0, 924_530.0), (11_318_756.0, 8_680_474.0, 7_269_961.0, 336_294.0), (-438_721.0, -133_916.0, -190_634.0)),
    year(2023, (13_903_964.0, 4_905_713.0, 802_770.0, 862_785.0), (11_197_017.0, 8_370_372.0, 6_867_457.0, 230_251.0), (-430_914.0, -108_309.0, -213_471.0)),
    year(2024, (16_256_163.0, 6_039_027.0, 863_008.0, 1_614_794.0), (14_118_371.0, 10_967_363.0, 9_308_517.0, 252_608.0), (-600_384.0, -238_112.0, -225_018.0)),
    year(2025, (15_992_253.0, 5_988_313.0, 645_954.0, 1_350_095.0), (15_713_348.0, 12_735_467.0, 11_085_593.0, 274_517.0), (-929_734.0, -575_735.0, -306_972.0)),
    year(2026, (17_115_849.0, 7_767_762.0, 1_238_897.0, -549_373.0), (17_282_581.0, 14_100_160.0, 12_252_706.0, 240_746.0), (-889_145.0, -506_709.0, -94_673.0)),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each year's parts and reconciling items are the summaries'
    /// consolidated totals: assets, liabilities (with equity, the whole),
    /// and profit before income taxes.
    #[test]
    fn sums_to_the_consolidated_totals() {
        let consolidated = [
            (18_958_123.0, 11_388_497.0, 1_006_986.0), (19_349_164.0, 11_115_069.0, 1_114_973.0),
            (20_419_122.0, 11_853_332.0, 979_375.0), (20_461_465.0, 12_175_442.0, 789_918.0),
            (21_921_030.0, 12_548_191.0, 914_053.0), (23_973_153.0, 13_200_607.0, 1_070_190.0),
            (24_670_067.0, 13_167_776.0, 879_565.0), (29_774_150.0, 16_768_278.0, 1_642_384.0),
            (30_775_867.0, 18_148_045.0, 1_317_640.0), (33_509_285.0, 21_361_213.0, -403_300.0),
        ];
        for (y, (assets, liabilities, profit)) in BY_BUSINESS.iter().zip(consolidated) {
            let (n, f, r) = (y.non_financial_services, y.financial_services, y.elimination);
            assert_eq!(n.0 + f.0 + r.0, assets, "{} assets", y.year_end);
            assert_eq!(n.1 + f.1 + r.1, liabilities, "{} liabilities", y.year_end);
            assert_eq!(n.3 + f.3 + r.2, profit, "{} profit", y.year_end);
        }
    }
}

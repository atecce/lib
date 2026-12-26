//! Every 10-Q's and 10-K's statements as filed, oldest first, synthesized
//! from the filings' text by lib's perl/literals.pl and this company's
//! specs. Generated: regenerate rather than edit.


/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn lease_maturities() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 12, 28).unwrap(),
            years: &[("2020 (remaining nine months)", 1_074_000_000.0), ("2021", 1_432_000_000.0), ("2022", 1_253_000_000.0), ("2023", 1_012_000_000.0), ("2024", 870_000_000.0), ("Thereafter", 4_500_000_000.0)],
            total: 10_141_000_000.0,
            imputed_interest: Some(-1_682_000_000.0),
            present_value: Some(8_459_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 3, 28).unwrap(),
            years: &[("2020 (remaining six months)", 573_000_000.0), ("2021", 1_468_000_000.0), ("2022", 1_336_000_000.0), ("2023", 1_140_000_000.0), ("2024", 977_000_000.0), ("Thereafter", 5_189_000_000.0)],
            total: 10_683_000_000.0,
            imputed_interest: Some(-1_429_000_000.0),
            present_value: Some(9_254_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 6, 27).unwrap(),
            years: &[("2020 (remaining three months)", 314_000_000.0), ("2021", 1_545_000_000.0), ("2022", 1_395_000_000.0), ("2023", 1_233_000_000.0), ("2024", 1_021_000_000.0), ("Thereafter", 5_431_000_000.0)],
            total: 10_939_000_000.0,
            imputed_interest: Some(-1_476_000_000.0),
            present_value: Some(9_463_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 9, 26).unwrap(),
            years: &[("2021", 1_536_000_000.0), ("2022", 1_504_000_000.0), ("2023", 1_371_000_000.0), ("2024", 1_098_000_000.0), ("2025", 985_000_000.0), ("Thereafter", 4_740_000_000.0)],
            total: 11_234_000_000.0,
            imputed_interest: Some(-1_392_000_000.0),
            present_value: Some(9_842_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2021, 9, 25).unwrap(),
            years: &[("2022", 1_733_000_000.0), ("2023", 1_683_000_000.0), ("2024", 1_598_000_000.0), ("2025", 1_297_000_000.0), ("2026", 1_087_000_000.0), ("Thereafter", 6_055_000_000.0)],
            total: 13_453_000_000.0,
            imputed_interest: Some(-1_650_000_000.0),
            present_value: Some(11_803_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 9, 24).unwrap(),
            years: &[("2023", 1_913_000_000.0), ("2024", 1_872_000_000.0), ("2025", 1_758_000_000.0), ("2026", 1_430_000_000.0), ("2027", 1_177_000_000.0), ("Thereafter", 5_986_000_000.0)],
            total: 14_136_000_000.0,
            imputed_interest: Some(-1_725_000_000.0),
            present_value: Some(12_411_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(),
            years: &[("2024", 1_915_000_000.0), ("2025", 2_026_000_000.0), ("2026", 1_852_000_000.0), ("2027", 1_403_000_000.0), ("2028", 1_215_000_000.0), ("Thereafter", 6_855_000_000.0)],
            total: 15_266_000_000.0,
            imputed_interest: Some(-2_424_000_000.0),
            present_value: Some(12_842_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2024, 9, 28).unwrap(),
            years: &[("2025", 1_991_000_000.0), ("2026", 2_045_000_000.0), ("2027", 1_733_000_000.0), ("2028", 1_398_000_000.0), ("2029", 1_223_000_000.0), ("Thereafter", 6_400_000_000.0)],
            total: 14_790_000_000.0,
            imputed_interest: Some(-2_360_000_000.0),
            present_value: Some(12_430_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 27).unwrap(),
            years: &[("2026", 2_530_000_000.0), ("2027", 2_061_000_000.0), ("2028", 1_899_000_000.0), ("2029", 1_633_000_000.0), ("2030", 1_424_000_000.0), ("Thereafter", 6_757_000_000.0)],
            total: 16_304_000_000.0,
            imputed_interest: Some(-2_584_000_000.0),
            present_value: Some(13_720_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 26).unwrap(),
            years: &[("2027", 2_705_000_000.0), ("2028", 2_122_000_000.0), ("2029", 2_046_000_000.0), ("2030", 1_673_000_000.0), ("2031", 1_457_000_000.0), ("Thereafter", 7_126_000_000.0)],
            total: 17_129_000_000.0,
            imputed_interest: Some(-2_761_000_000.0),
            present_value: Some(14_368_000_000.0),
        },
    ];
    ALL
}

/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn debt_maturities() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2015, 9, 26).unwrap(),
            years: &[("2016", 2_500_000_000.0), ("2017", 3_500_000_000.0), ("2018", 6_000_000_000.0), ("2019", 3_775_000_000.0), ("2020", 5_581_000_000.0), ("Thereafter", 34_345_000_000.0)],
            total: 55_701_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2016, 9, 24).unwrap(),
            years: &[("2017", 3_500_000_000.0), ("2018", 6_500_000_000.0), ("2019", 6_834_000_000.0), ("2020", 6_454_000_000.0), ("2021", 7_750_000_000.0), ("Thereafter", 47_346_000_000.0)],
            total: 78_384_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2017, 9, 30).unwrap(),
            years: &[("2018", 6_500_000_000.0), ("2019", 8_863_000_000.0), ("2020", 9_220_000_000.0), ("2021", 7_750_000_000.0), ("2022", 10_297_000_000.0), ("Thereafter", 61_391_000_000.0)],
            total: 104_021_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2018, 9, 29).unwrap(),
            years: &[("2019", 8_797_000_000.0), ("2020", 10_183_000_000.0), ("2021", 8_750_000_000.0), ("2022", 8_583_000_000.0), ("2023", 9_395_000_000.0), ("Thereafter", 58_485_000_000.0)],
            total: 104_193_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 9, 28).unwrap(),
            years: &[("2020", 10_270_000_000.0), ("2021", 8_750_000_000.0), ("2022", 9_528_000_000.0), ("2023", 9_290_000_000.0), ("2024", 10_039_000_000.0), ("Thereafter", 53_802_000_000.0)],
            total: 101_679_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 9, 26).unwrap(),
            years: &[("2021", 8_750_000_000.0), ("2022", 9_569_000_000.0), ("2023", 11_389_000_000.0), ("2024", 10_115_000_000.0), ("2025", 10_914_000_000.0), ("Thereafter", 55_341_000_000.0)],
            total: 106_078_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2021, 9, 25).unwrap(),
            years: &[("2022", 9_583_000_000.0), ("2023", 11_391_000_000.0), ("2024", 10_202_000_000.0), ("2025", 10_914_000_000.0), ("2026", 11_408_000_000.0), ("Thereafter", 64_565_000_000.0)],
            total: 118_063_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 9, 24).unwrap(),
            years: &[("2023", 11_139_000_000.0), ("2024", 9_910_000_000.0), ("2025", 10_645_000_000.0), ("2026", 11_209_000_000.0), ("2027", 9_631_000_000.0), ("Thereafter", 59_290_000_000.0)],
            total: 111_824_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(),
            years: &[("2024", 9_943_000_000.0), ("2025", 10_775_000_000.0), ("2026", 12_265_000_000.0), ("2027", 9_786_000_000.0), ("2028", 7_800_000_000.0), ("Thereafter", 56_003_000_000.0)],
            total: 106_572_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2024, 9, 28).unwrap(),
            years: &[("2025", 10_930_000_000.0), ("2026", 12_342_000_000.0), ("2027", 9_936_000_000.0), ("2028", 7_800_000_000.0), ("2029", 5_153_000_000.0), ("Thereafter", 51_180_000_000.0)],
            total: 97_341_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 27).unwrap(),
            years: &[("2026", 12_393_000_000.0), ("2027", 10_078_000_000.0), ("2028", 9_300_000_000.0), ("2029", 5_235_000_000.0), ("2030", 4_972_000_000.0), ("Thereafter", 49_303_000_000.0)],
            total: 91_281_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 26).unwrap(),
            years: &[("2027", 9_991_000_000.0), ("2028", 9_300_000_000.0), ("2029", 5_175_000_000.0), ("2030", 4_956_000_000.0), ("2031", 3_750_000_000.0), ("Thereafter", 45_506_000_000.0)],
            total: 78_678_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
    ];
    ALL
}

/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn intangible_amortization() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2006, 9, 30).unwrap(),
            years: &[("2007", 24_000_000.0), ("2008", 21_000_000.0), ("2009", 18_000_000.0), ("2010", 14_000_000.0), ("2011", 13_000_000.0), ("Thereafter", 49_000_000.0)],
            total: 139_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2007, 9, 29).unwrap(),
            years: &[("2008", 52_000_000.0), ("2009", 37_000_000.0), ("2010", 28_000_000.0), ("2011", 25_000_000.0), ("2012", 19_000_000.0), ("Thereafter", 38_000_000.0)],
            total: 199_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2008, 9, 27).unwrap(),
            years: &[("2009", 50_000_000.0), ("2010", 35_000_000.0), ("2011", 32_000_000.0), ("2012", 26_000_000.0), ("2013", 13_000_000.0), ("Thereafter", 29_000_000.0)],
            total: 185_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2009, 9, 26).unwrap(),
            years: &[("2010", 40_000_000.0), ("2011", 37_000_000.0), ("2012", 28_000_000.0), ("2013", 13_000_000.0), ("2014", 10_000_000.0), ("Thereafter", 19_000_000.0)],
            total: 147_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2010, 9, 25).unwrap(),
            years: &[("2011", 83_000_000.0), ("2012", 74_000_000.0), ("2013", 39_000_000.0), ("2014", 18_000_000.0), ("2015", 17_000_000.0), ("Thereafter", 11_000_000.0)],
            total: 242_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2011, 9, 24).unwrap(),
            years: &[("2012", 520_000_000.0), ("2013", 596_000_000.0), ("2014", 608_000_000.0), ("2015", 441_000_000.0), ("2016", 426_000_000.0), ("Thereafter", 845_000_000.0)],
            total: 3_436_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2012, 9, 29).unwrap(),
            years: &[("2013", 673_000_000.0), ("2014", 737_000_000.0), ("2015", 753_000_000.0), ("2016", 758_000_000.0), ("2017", 635_000_000.0), ("Thereafter", 568_000_000.0)],
            total: 4_124_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2013, 9, 28).unwrap(),
            years: &[("2014", 1_050_000_000.0), ("2015", 985_000_000.0), ("2016", 833_000_000.0), ("2017", 606_000_000.0), ("2018", 434_000_000.0), ("Thereafter", 171_000_000.0)],
            total: 4_079_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2014, 9, 27).unwrap(),
            years: &[("2015", 1_204_000_000.0), ("2016", 1_083_000_000.0), ("2017", 825_000_000.0), ("2018", 592_000_000.0), ("2019", 175_000_000.0), ("Thereafter", 163_000_000.0)],
            total: 4_042_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2015, 9, 26).unwrap(),
            years: &[("2016", 1_288_000_000.0), ("2017", 1_033_000_000.0), ("2018", 786_000_000.0), ("2019", 342_000_000.0), ("2020", 166_000_000.0), ("Thereafter", 178_000_000.0)],
            total: 3_793_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2016, 9, 24).unwrap(),
            years: &[("2017", 1_197_000_000.0), ("2018", 902_000_000.0), ("2019", 449_000_000.0), ("2020", 255_000_000.0), ("2021", 175_000_000.0), ("Thereafter", 128_000_000.0)],
            total: 3_106_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2017, 9, 30).unwrap(),
            years: &[("2018", 948_000_000.0), ("2019", 505_000_000.0), ("2020", 323_000_000.0), ("2021", 222_000_000.0), ("2022", 131_000_000.0), ("Thereafter", 69_000_000.0)],
            total: 2_198_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 26).unwrap(),
            years: &[("2027", 6_617_000_000.0), ("2028", 6_044_000_000.0), ("2029", 5_517_000_000.0), ("2030", 3_815_000_000.0), ("2031", 756_000_000.0), ("Thereafter", 1_412_000_000.0)],
            total: 24_161_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
    ];
    ALL
}

/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn purchase_obligations() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2017, 9, 30).unwrap(),
            years: &[("2018", 1_798_000_000.0), ("2019", 2_675_000_000.0), ("2020", 1_626_000_000.0), ("2021", 1_296_000_000.0), ("2022", 1_268_000_000.0), ("Thereafter", 14_000_000.0)],
            total: 8_677_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2018, 9, 29).unwrap(),
            years: &[("2019", 2_447_000_000.0), ("2020", 3_202_000_000.0), ("2021", 1_749_000_000.0), ("2022", 1_596_000_000.0), ("2023", 268_000_000.0), ("Thereafter", 66_000_000.0)],
            total: 9_328_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 9, 28).unwrap(),
            years: &[("2020", 2_476_000_000.0), ("2021", 2_386_000_000.0), ("2022", 1_859_000_000.0), ("2023", 1_162_000_000.0), ("2024", 218_000_000.0), ("Thereafter", 110_000_000.0)],
            total: 8_211_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 9, 24).unwrap(),
            years: &[("2023", 13_488_000_000.0), ("2024", 4_876_000_000.0), ("2025", 1_418_000_000.0), ("2026", 6_780_000_000.0), ("2027", 312_000_000.0), ("Thereafter", 412_000_000.0)],
            total: 27_286_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(),
            years: &[("2023 (remaining nine months)", 2_899_000_000.0), ("2024", 2_897_000_000.0), ("2025", 1_584_000_000.0), ("2026", 6_554_000_000.0), ("2027", 348_000_000.0), ("Thereafter", 444_000_000.0)],
            total: 14_726_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(),
            years: &[("2023 (remaining six months)", 2_263_000_000.0), ("2024", 2_716_000_000.0), ("2025", 2_028_000_000.0), ("2026", 2_602_000_000.0), ("2027", 571_000_000.0), ("Thereafter", 5_897_000_000.0)],
            total: 16_077_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(),
            years: &[("2023 (remaining three months)", 1_260_000_000.0), ("2024", 3_417_000_000.0), ("2025", 1_990_000_000.0), ("2026", 3_079_000_000.0), ("2027", 1_013_000_000.0), ("Thereafter", 8_198_000_000.0)],
            total: 18_957_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(),
            years: &[("2024", 4_258_000_000.0), ("2025", 2_674_000_000.0), ("2026", 3_434_000_000.0), ("2027", 1_277_000_000.0), ("2028", 5_878_000_000.0), ("Thereafter", 3_215_000_000.0)],
            total: 20_736_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2024, 9, 28).unwrap(),
            years: &[("2025", 3_206_000_000.0), ("2026", 2_440_000_000.0), ("2027", 1_156_000_000.0), ("2028", 3_121_000_000.0), ("2029", 633_000_000.0), ("Thereafter", 670_000_000.0)],
            total: 11_226_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 27).unwrap(),
            years: &[("2026", 4_752_000_000.0), ("2027", 3_708_000_000.0), ("2028", 1_981_000_000.0), ("2029", 1_306_000_000.0), ("2030", 788_000_000.0), ("Thereafter", 773_000_000.0)],
            total: 13_308_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 12, 27).unwrap(),
            years: &[("2026 (remaining nine months)", 4_754_000_000.0), ("2027", 8_066_000_000.0), ("2028", 7_005_000_000.0), ("2029", 6_538_000_000.0), ("2030", 5_992_000_000.0), ("Thereafter", 827_000_000.0)],
            total: 33_182_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2026, 3, 28).unwrap(),
            years: &[("2026 (remaining six months)", 2_994_000_000.0), ("2027", 7_343_000_000.0), ("2028", 6_130_000_000.0), ("2029", 5_394_000_000.0), ("2030", 5_281_000_000.0), ("Thereafter", 549_000_000.0)],
            total: 27_691_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 27).unwrap(),
            years: &[("2026 (remaining three months)", 2_053_000_000.0), ("2027", 7_652_000_000.0), ("2028", 6_406_000_000.0), ("2029", 5_421_000_000.0), ("2030", 5_481_000_000.0), ("Thereafter", 615_000_000.0)],
            total: 27_628_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 26).unwrap(),
            years: &[("2027", 6_712_000_000.0), ("2028", 6_418_000_000.0), ("2029", 5_515_000_000.0), ("2030", 5_494_000_000.0), ("2031", 178_000_000.0), ("Thereafter", 527_000_000.0)],
            total: 24_844_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
    ];
    ALL
}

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

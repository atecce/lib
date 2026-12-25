//! Every 10-Q's and 10-K's statements as filed, oldest first, synthesized
//! from the filings' text by lib's perl/literals.pl and this company's
//! specs. Generated: regenerate rather than edit.


/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn debt_maturities() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(),
            years: &[("2020", 1_414_000_000.0), ("2021", 2_291_000_000.0), ("2022", 2_037_000_000.0), ("2023", 1_785_000_000.0), ("2024", 2_398_000_000.0), ("Thereafter", 2_567_000_000.0)],
            total: 12_492_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(),
            years: &[("2021", 1_818_000_000.0), ("2022", 1_935_000_000.0), ("2023", 2_406_000_000.0), ("2024", 1_851_000_000.0), ("2025", 1_979_000_000.0), ("Thereafter", 580_000_000.0)],
            total: 10_569_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(),
            years: &[("2022", 1_095_000_000.0), ("2023", 2_456_000_000.0), ("2024", 1_060_000_000.0), ("2025", 178_000_000.0), ("2026", 64_000_000.0), ("Thereafter", 527_000_000.0)],
            total: 5_380_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(),
            years: &[("2023", 1_020_000_000.0), ("2024", 685_000_000.0), ("2025", 39_000_000.0), ("2026", 35_000_000.0), ("2027", 25_000_000.0), ("Thereafter", 257_000_000.0)],
            total: 2_061_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(),
            years: &[("2024", 1_978_000_000.0), ("2025", 1_667_000_000.0), ("2026", 494_000_000.0), ("2027", 276_000_000.0), ("2028", 44_000_000.0), ("Thereafter", 224_000_000.0)],
            total: 4_683_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            years: &[("2025", 2_353_000_000.0), ("2026", 4_116_000_000.0), ("2027", 699_000_000.0), ("2028", 243_000_000.0), ("2029", 95_000_000.0), ("Thereafter", 401_000_000.0)],
            total: 7_907_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            years: &[("2026", 1_576_000_000.0), ("2027", 1_233_000_000.0), ("2028", 649_000_000.0), ("2029", 4_386_000_000.0), ("2030", 89_000_000.0), ("Thereafter", 244_000_000.0)],
            total: 8_177_000_000.0,
            imputed_interest: None,
            present_value: None,
        },
    ];
    ALL
}

/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn operating_lease_maturities() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 3, 31).unwrap(),
            years: &[("Nine months ending December 31, 2019", 209_220_000.0), ("2020", 258_435_000.0), ("2021", 228_692_000.0), ("2022", 182_345_000.0), ("2023", 153_498_000.0), ("Thereafter", 477_857_000.0)],
            total: 1_510_047_000.0,
            imputed_interest: Some(300_799_000.0),
            present_value: Some(1_209_248_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 6, 30).unwrap(),
            years: &[("Six months ending December 31, 2019", 147_583_000.0), ("2020", 279_622_000.0), ("2021", 247_142_000.0), ("2022", 198_809_000.0), ("2023", 166_428_000.0), ("Thereafter", 517_982_000.0)],
            total: 1_557_566_000.0,
            imputed_interest: Some(306_677_000.0),
            present_value: Some(1_250_889_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 9, 30).unwrap(),
            years: &[("Three months ending December 31, 2019", 76_000_000.0), ("2020", 289_000_000.0), ("2021", 256_000_000.0), ("2022", 206_000_000.0), ("2023", 174_000_000.0), ("Thereafter", 562_000_000.0)],
            total: 1_563_000_000.0,
            imputed_interest: Some(312_000_000.0),
            present_value: Some(1_251_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(),
            years: &[("2020", 296_000_000.0), ("2021", 262_000_000.0), ("2022", 210_000_000.0), ("2023", 174_000_000.0), ("2024", 146_000_000.0), ("Thereafter", 372_000_000.0)],
            total: 1_460_000_000.0,
            imputed_interest: Some(276_000_000.0),
            present_value: Some(1_184_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(),
            years: &[("2021", 366_000_000.0), ("2022", 327_000_000.0), ("2023", 279_000_000.0), ("2024", 245_000_000.0), ("2025", 204_000_000.0), ("Thereafter", 425_000_000.0)],
            total: 1_846_000_000.0,
            imputed_interest: Some(306_000_000.0),
            present_value: Some(1_540_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(),
            years: &[("2022", 458_000_000.0), ("2023", 412_000_000.0), ("2024", 366_000_000.0), ("2025", 319_000_000.0), ("2026", 232_000_000.0), ("Thereafter", 595_000_000.0)],
            total: 2_382_000_000.0,
            imputed_interest: Some(343_000_000.0),
            present_value: Some(2_039_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(),
            years: &[("2023", 610_000_000.0), ("2024", 558_000_000.0), ("2025", 490_000_000.0), ("2026", 383_000_000.0), ("2027", 300_000_000.0), ("Thereafter", 805_000_000.0)],
            total: 3_146_000_000.0,
            imputed_interest: Some(497_000_000.0),
            present_value: Some(2_649_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(),
            years: &[("2024", 892_000_000.0), ("2025", 831_000_000.0), ("2026", 706_000_000.0), ("2027", 603_000_000.0), ("2028", 508_000_000.0), ("Thereafter", 1_820_000_000.0)],
            total: 5_360_000_000.0,
            imputed_interest: Some(1_017_000_000.0),
            present_value: Some(4_343_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            years: &[("2025", 1_066_000_000.0), ("2026", 958_000_000.0), ("2027", 843_000_000.0), ("2028", 742_000_000.0), ("2029", 642_000_000.0), ("Thereafter", 2_428_000_000.0)],
            total: 6_679_000_000.0,
            imputed_interest: Some(1_269_000_000.0),
            present_value: Some(5_410_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            years: &[("2026", 1_241_000_000.0), ("2027", 1_127_000_000.0), ("2028", 1_012_000_000.0), ("2029", 879_000_000.0), ("2030", 787_000_000.0), ("Thereafter", 2_668_000_000.0)],
            total: 7_714_000_000.0,
            imputed_interest: Some(1_371_000_000.0),
            present_value: Some(6_343_000_000.0),
        },
    ];
    ALL
}

/// Each filing's crate::disclosures::MaturityLadder, oldest first: a static, in the binary's
/// read-only data.
pub fn finance_lease_maturities() -> &'static [crate::disclosures::MaturityLadder] {
    static ALL: &[crate::disclosures::MaturityLadder] = &[
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 3, 31).unwrap(),
            years: &[("Nine months ending December 31, 2019", 315_700_000.0), ("2020", 413_362_000.0), ("2021", 621_471_000.0), ("2022", 277_952_000.0), ("2023", 8_142_000.0), ("Thereafter", 15_992_000.0)],
            total: 1_652_619_000.0,
            imputed_interest: Some(161_577_000.0),
            present_value: Some(1_491_042_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 6, 30).unwrap(),
            years: &[("Six months ending December 31, 2019", 237_862_000.0), ("2020", 372_881_000.0), ("2021", 654_080_000.0), ("2022", 559_243_000.0), ("2023", 10_297_000.0), ("Thereafter", 17_223_000.0)],
            total: 1_851_586_000.0,
            imputed_interest: Some(191_775_000.0),
            present_value: Some(1_659_811_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 9, 30).unwrap(),
            years: &[("Three months ending December 31, 2019", 122_000_000.0), ("2020", 474_000_000.0), ("2021", 456_000_000.0), ("2022", 576_000_000.0), ("2023", 141_000_000.0), ("Thereafter", 18_000_000.0)],
            total: 1_787_000_000.0,
            imputed_interest: Some(183_000_000.0),
            present_value: Some(1_604_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(),
            years: &[("2020", 474_000_000.0), ("2021", 478_000_000.0), ("2022", 600_000_000.0), ("2023", 224_000_000.0), ("2024", 5_000_000.0), ("Thereafter", 13_000_000.0)],
            total: 1_794_000_000.0,
            imputed_interest: Some(176_000_000.0),
            present_value: Some(1_618_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(),
            years: &[("2021", 462_000_000.0), ("2022", 446_000_000.0), ("2023", 412_000_000.0), ("2024", 299_000_000.0), ("2025", 9_000_000.0), ("Thereafter", 7_000_000.0)],
            total: 1_635_000_000.0,
            imputed_interest: Some(167_000_000.0),
            present_value: Some(1_468_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(),
            years: &[("2022", 587_000_000.0), ("2023", 524_000_000.0), ("2024", 381_000_000.0), ("2025", 102_000_000.0), ("2026", 45_000_000.0), ("Thereafter", 9_000_000.0)],
            total: 1_648_000_000.0,
            imputed_interest: Some(156_000_000.0),
            present_value: Some(1_492_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(),
            years: &[("2023", 534_000_000.0), ("2024", 387_000_000.0), ("2025", 122_000_000.0), ("2026", 52_000_000.0), ("2027", 31_000_000.0), ("Thereafter", 4_000_000.0)],
            total: 1_130_000_000.0,
            imputed_interest: Some(76_000_000.0),
            present_value: Some(1_054_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(),
            years: &[("2024", 418_000_000.0), ("2025", 81_000_000.0), ("2026", 57_000_000.0), ("2027", 38_000_000.0), ("2028", 2_000_000.0), ("Thereafter", 4_000_000.0)],
            total: 600_000_000.0,
            imputed_interest: Some(27_000_000.0),
            present_value: Some(573_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            years: &[("2025", 122_000_000.0), ("2026", 84_000_000.0), ("2027", 69_000_000.0), ("2028", 27_000_000.0), ("2029", 22_000_000.0), ("Thereafter", 45_000_000.0)],
            total: 369_000_000.0,
            imputed_interest: Some(34_000_000.0),
            present_value: Some(335_000_000.0),
        },
        crate::disclosures::MaturityLadder {
            date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            years: &[("2026", 80_000_000.0), ("2027", 72_000_000.0), ("2028", 27_000_000.0), ("2029", 22_000_000.0), ("2030", 22_000_000.0), ("Thereafter", 23_000_000.0)],
            total: 246_000_000.0,
            imputed_interest: Some(23_000_000.0),
            present_value: Some(223_000_000.0),
        },
    ];
    ALL
}

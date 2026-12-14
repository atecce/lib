//! Every 10-Q's and 10-K's statements as filed, oldest first, synthesized
//! from the filings' text by lib's perl/literals.pl and this company's
//! specs. Generated: regenerate rather than edit.


/// The schedules of each filing (crate::schedule), oldest first: a
/// static, in the binary's read-only data, filed once and so never built.
pub fn schedules() -> &'static [crate::schedule::Schedule] {
    static ALL: &[crate::schedule::Schedule] = &[
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 1, 27).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 4, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 7, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 10, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 1, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.31),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 4, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.085),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 7, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.085),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 10, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.085),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 1, 25).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.34),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 4, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.085),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 7, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.0975),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 10, 25).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.0975),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 1, 31).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.395),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 5, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.115),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 7, 31).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.115),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 10, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.115),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 1, 29).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.485),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 4, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.14),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 7, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.14),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 10, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.14),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 1, 28).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.57),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 4, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.15),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 7, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.15),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 10, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.15),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2019, 1, 27).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid per common share", 0.61),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2013, 1, 27).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.075 per common share)", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2014, 1, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.075 per common share)", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2015, 1, 25).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.075 per common share)", 0.075),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2016, 1, 31).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.310 per common share)", 0.31),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2017, 1, 29).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.340 per common share)", 0.34),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2018, 1, 28).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.395 per common share)", 0.395),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2019, 1, 27).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.485 per common share)", 0.485),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2019, 4, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.160 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2019, 7, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2019, 10, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2020, 1, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.570 per common share)", 0.57),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2020, 4, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2020, 7, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2020, 10, 25).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2021, 1, 31).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.610 per common share)", 0.61),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2021, 5, 2).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2021, 8, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2021, 10, 31).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2022, 1, 30).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2022, 5, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2022, 7, 31).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2022, 10, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2023, 1, 29).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2023, 4, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2023, 7, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2023, 10, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2024, 1, 28).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.16 per common share)", 0.16),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2024, 4, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.04 per common share)", 0.04),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2024, 7, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.01 per common share)", 0.01),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2024, 10, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.01 per common share)", 0.01),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2025, 1, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.016 per common share)", 0.016),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2025, 4, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.01 per common share)", 0.01),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2025, 7, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.01 per common share)", 0.01),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2025, 10, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.01 per common share)", 0.01),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2026, 1, 25).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.016 per common share)", 0.016),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2026, 4, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.01 per common share)", 0.01),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2026, 7, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.25 per common share)", 0.25),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share in label",
            date: chrono::NaiveDate::from_ymd_opt(2026, 10, 25).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared and paid ($0.25 per common share)", 0.25),
            ],
        },
    ];
    ALL
}

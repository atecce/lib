//! Every 10-Q's and 10-K's statements as filed, oldest first, synthesized
//! from the filings' text by lib's perl/literals.pl and this company's
//! specs. Generated: regenerate rather than edit.


/// The schedules of each filing (crate::schedule), oldest first: a
/// static, in the binary's read-only data, filed once and so never built.
pub fn schedules() -> &'static [crate::schedule::Schedule] {
    static ALL: &[crate::schedule::Schedule] = &[
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2012, 9, 29).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per common share", 2.65),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2012, 12, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 2.65),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 3, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 2.65),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 6, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 3.05),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 9, 28).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 11.4),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2013, 12, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 3.05),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 3, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 3.05),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 6, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 0.47),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 9, 27).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 1.82),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2014, 12, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per common share", 0.47),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 3, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.47),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 6, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.52),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 9, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 1.98),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2015, 12, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.52),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 3, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.52),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 6, 25).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.57),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 9, 24).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 2.18),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2016, 12, 31).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.57),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 4, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.57),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 7, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.63),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 9, 30).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 2.4),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2017, 12, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.63),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 3, 31).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.63),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 6, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Cash dividends declared per share", 0.73),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 9, 29).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 2.72),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2018, 12, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.73),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2019, 3, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.73),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2019, 6, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.77),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2019, 9, 28).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 3.0),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2019, 12, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.77),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2020, 3, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.77),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2020, 6, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.82),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2020, 9, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Cash dividends declared per share", 0.795),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2020, 12, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.205),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2021, 3, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.205),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2021, 6, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.22),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2021, 9, 25).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.85),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2021, 12, 25).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.22),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2022, 3, 26).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.22),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2022, 6, 25).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.23),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2022, 9, 24).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.9),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.23),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2023, 4, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.23),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2023, 7, 1).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.24),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.94),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2023, 12, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.24),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2024, 3, 30).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.24),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2024, 6, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.25),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2024, 9, 28).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.98),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2024, 12, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.25),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2025, 3, 29).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.25),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2025, 6, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.26),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 27).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 1.02),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2025, 12, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.26),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2026, 3, 28).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.26),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 27).unwrap(),
            period: Some(crate::Period::ThreeMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 0.27),
            ],
        },
        crate::schedule::Schedule {
            name: "dividends per share",
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 26).unwrap(),
            period: Some(crate::Period::TwelveMonths),
            lines: &[
                ("Dividends and dividend equivalents declared per share or RSU", 1.06),
            ],
        },
    ];
    ALL
}

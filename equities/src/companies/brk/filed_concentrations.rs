//! Where Berkshire's equity securities are concentrated, each 10-Q and
//! 10-K, as its investments note says it, oldest first: synthesized from
//! the filings' text by lib's perl/concentrations.pl. Generated:
//! regenerate rather than edit.

use super::LargestHoldings;

/// Each filing's LargestHoldings, oldest first: a static, in the
/// binary's read-only data.
pub fn largest_holdings() -> &'static [LargestHoldings] {
    static ALL: &[LargestHoldings] = &[
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2013, 12, 31).unwrap(),
            share_of_fair_value: 0.55,
            holdings: &[("American Express Company", Some(13800000000.0)), ("Wells Fargo & Company", Some(21900000000.0)), ("International Business Machines Corporation", Some(12800000000.0)), ("The Coca-Cola Company", Some(16500000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2014, 3, 31).unwrap(),
            share_of_fair_value: 0.56,
            holdings: &[("American Express Company", Some(13600000000.0)), ("Wells Fargo & Company", Some(24000000000.0)), ("International Business Machines Corporation", Some(13200000000.0)), ("The Coca-Cola Company", Some(15500000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2014, 6, 30).unwrap(),
            share_of_fair_value: 0.58,
            holdings: &[("American Express Company", Some(14400000000.0)), ("Wells Fargo & Company", Some(25400000000.0)), ("International Business Machines Corporation", Some(12700000000.0)), ("The Coca-Cola Company", Some(16900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2014, 9, 30).unwrap(),
            share_of_fair_value: 0.58,
            holdings: &[("American Express Company", Some(13300000000.0)), ("Wells Fargo & Company", Some(25100000000.0)), ("International Business Machines Corporation", Some(13400000000.0)), ("The Coca-Cola Company", Some(17100000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2014, 12, 31).unwrap(),
            share_of_fair_value: 0.59,
            holdings: &[("American Express Company", Some(14100000000.0)), ("Wells Fargo & Company", Some(26500000000.0)), ("International Business Machines Corporation", Some(12300000000.0)), ("The Coca-Cola Company", Some(16900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2015, 3, 31).unwrap(),
            share_of_fair_value: 0.58,
            holdings: &[("American Express Company", Some(11800000000.0)), ("Wells Fargo & Company", Some(26700000000.0)), ("International Business Machines Corporation", Some(12800000000.0)), ("The Coca-Cola Company", Some(16200000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2015, 6, 30).unwrap(),
            share_of_fair_value: 0.58,
            holdings: &[("American Express Company", Some(11800000000.0)), ("Wells Fargo & Company", Some(27600000000.0)), ("International Business Machines Corporation", Some(12900000000.0)), ("The Coca-Cola Company", Some(15700000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2015, 9, 30).unwrap(),
            share_of_fair_value: 0.58,
            holdings: &[("American Express Company", Some(11200000000.0)), ("Wells Fargo & Company", Some(25200000000.0)), ("International Business Machines Corporation", Some(11700000000.0)), ("The Coca-Cola Company", Some(16000000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2015, 12, 31).unwrap(),
            share_of_fair_value: 0.59,
            holdings: &[("American Express Company", Some(10500000000.0)), ("Wells Fargo & Company", Some(27200000000.0)), ("International Business Machines Corporation", Some(11200000000.0)), ("The Coca-Cola Company", Some(17200000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2016, 3, 31).unwrap(),
            share_of_fair_value: 0.6,
            holdings: &[("American Express Company", Some(9300000000.0)), ("Wells Fargo & Company", Some(24200000000.0)), ("International Business Machines Corporation", Some(12300000000.0)), ("The Coca-Cola Company", Some(18600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2016, 6, 30).unwrap(),
            share_of_fair_value: 0.61,
            holdings: &[("American Express Company", Some(9200000000.0)), ("Wells Fargo & Company", Some(23700000000.0)), ("International Business Machines Corporation", Some(12300000000.0)), ("The Coca-Cola Company", Some(18100000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2016, 9, 30).unwrap(),
            share_of_fair_value: 0.6,
            holdings: &[("American Express Company", Some(9700000000.0)), ("Wells Fargo & Company", Some(22100000000.0)), ("International Business Machines Corporation", Some(12900000000.0)), ("The Coca-Cola Company", Some(16900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2016, 12, 31).unwrap(),
            share_of_fair_value: 0.56,
            holdings: &[("American Express Company", Some(11200000000.0)), ("Wells Fargo & Company", Some(27600000000.0)), ("International Business Machines Corporation", Some(13500000000.0)), ("The Coca-Cola Company", Some(16600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2017, 3, 31).unwrap(),
            share_of_fair_value: 0.65,
            holdings: &[("American Express Company", Some(12000000000.0)), ("Apple Inc.", Some(19200000000.0)), ("The Coca-Cola Company", Some(17000000000.0)), ("International Business Machines Corporation", Some(11200000000.0)), ("Wells Fargo & Company", Some(27800000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2017, 6, 30).unwrap(),
            share_of_fair_value: 0.62,
            holdings: &[("American Express Company", Some(12800000000.0)), ("Apple Inc.", Some(19400000000.0)), ("The Coca-Cola Company", Some(17900000000.0)), ("International Business Machines Corporation", Some(8300000000.0)), ("Wells Fargo & Company", Some(27300000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2017, 9, 30).unwrap(),
            share_of_fair_value: 0.62,
            holdings: &[("American Express Company", Some(13700000000.0)), ("Apple Inc.", Some(21300000000.0)), ("Bank of America Corporation", Some(17700000000.0)), ("The Coca-Cola Company", Some(18000000000.0)), ("Wells Fargo & Company", Some(26900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2017, 12, 31).unwrap(),
            share_of_fair_value: 0.65,
            holdings: &[("American Express Company", Some(15100000000.0)), ("Apple Inc.", Some(28200000000.0)), ("Bank of America Corporation", Some(20700000000.0)), ("The Coca-Cola Company", Some(18400000000.0)), ("Wells Fargo & Company", Some(29300000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2018, 3, 31).unwrap(),
            share_of_fair_value: 0.68,
            holdings: &[("American Express Company", Some(14100000000.0)), ("Apple Inc.", Some(40700000000.0)), ("Bank of America Corporation", Some(21000000000.0)), ("The Coca-Cola Company", Some(17400000000.0)), ("Wells Fargo & Company", Some(25200000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2018, 6, 30).unwrap(),
            share_of_fair_value: 0.7,
            holdings: &[("American Express Company", Some(14900000000.0)), ("Apple Inc.", Some(47200000000.0)), ("Bank of America Corporation", Some(19700000000.0)), ("The Coca-Cola Company", Some(17500000000.0)), ("Wells Fargo & Company", Some(26400000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2018, 9, 30).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", Some(16100000000.0)), ("Apple Inc.", Some(57600000000.0)), ("Bank of America Corporation", Some(26500000000.0)), ("The Coca-Cola Company", Some(18500000000.0)), ("Wells Fargo & Company", Some(24400000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2018, 12, 31).unwrap(),
            share_of_fair_value: 0.68,
            holdings: &[("American Express Company", Some(14500000000.0)), ("Apple Inc.", Some(40300000000.0)), ("Bank of America Corporation", Some(22600000000.0)), ("The Coca-Cola Company", Some(18900000000.0)), ("Wells Fargo & Company", Some(20700000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2019, 3, 31).unwrap(),
            share_of_fair_value: 0.68,
            holdings: &[("American Express Company", Some(16600000000.0)), ("Apple Inc.", Some(48500000000.0)), ("Bank of America Corporation", Some(25400000000.0)), ("The Coca-Cola Company", Some(18700000000.0)), ("Wells Fargo & Company", Some(20900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2019, 6, 30).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", Some(18700000000.0)), ("Apple Inc.", Some(50500000000.0)), ("Bank of America Corporation", Some(27600000000.0)), ("The Coca-Cola Company", Some(20400000000.0)), ("Company", Some(20500000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2019, 9, 30).unwrap(),
            share_of_fair_value: 0.66,
            holdings: &[("American Express Company", Some(17900000000.0)), ("Apple Inc.", Some(57000000000.0)), ("Bank of America Corporation", Some(27800000000.0)), ("The Coca-Cola Company", Some(21800000000.0)), ("Company", Some(20200000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(),
            share_of_fair_value: 0.67,
            holdings: &[("American Express Company", Some(18900000000.0)), ("Apple Inc.", Some(73700000000.0)), ("Bank of America Corporation", Some(33400000000.0)), ("The Coca-Cola Company", Some(22100000000.0)), ("Company", Some(18600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2020, 3, 31).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", Some(13000000000.0)), ("Apple Inc.", Some(63800000000.0)), ("Bank of America Corporation", Some(20200000000.0)), ("The Coca-Cola Company", Some(17700000000.0)), ("Company", Some(9900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2020, 6, 30).unwrap(),
            share_of_fair_value: 0.71,
            holdings: &[("American Express Company", Some(14400000000.0)), ("Apple Inc.", Some(91500000000.0)), ("Bank of America Corporation", Some(22600000000.0)), ("The Coca-Cola Company", Some(17900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2020, 9, 30).unwrap(),
            share_of_fair_value: 0.7,
            holdings: &[("American Express Company", Some(15200000000.0)), ("Apple Inc.", Some(111700000000.0)), ("Bank of America Corporation", Some(24900000000.0)), ("The Coca-Cola Company", Some(19700000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2020, 12, 31).unwrap(),
            share_of_fair_value: 0.68,
            holdings: &[("American Express Company", Some(18300000000.0)), ("Apple Inc.", Some(120400000000.0)), ("Bank of America Corporation", Some(31300000000.0)), ("The Coca-Cola Company", Some(21900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2021, 3, 31).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", Some(21400000000.0)), ("Apple Inc.", Some(110900000000.0)), ("Bank of America Corporation", Some(40000000000.0)), ("The Coca-Cola Company", Some(21100000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2021, 6, 30).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", Some(25100000000.0)), ("Apple Inc.", Some(124300000000.0)), ("Bank of America Corporation", Some(42600000000.0)), ("The Coca-Cola Company", Some(21600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2021, 9, 30).unwrap(),
            share_of_fair_value: 0.7,
            holdings: &[("American Express Company", Some(25400000000.0)), ("Apple Inc.", Some(128400000000.0)), ("Bank of America Corporation", Some(43900000000.0)), ("The Coca-Cola Company", Some(21000000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2021, 12, 31).unwrap(),
            share_of_fair_value: 0.73,
            holdings: &[("American Express Company", Some(24800000000.0)), ("Apple Inc.", Some(161200000000.0)), ("Bank of America Corporation", Some(46000000000.0)), ("The Coca-Cola Company", Some(23700000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2022, 3, 31).unwrap(),
            share_of_fair_value: 0.66,
            holdings: &[("American Express Company", Some(28400000000.0)), ("Apple Inc.", Some(159100000000.0)), ("Bank of America Corporation", Some(42600000000.0)), ("Chevron Corporation", Some(25900000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2022, 6, 30).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", Some(21000000000.0)), ("Apple Inc.", Some(125100000000.0)), ("Bank of America Corporation", Some(32200000000.0)), ("The Coca-Cola Company", Some(25200000000.0)), ("Chevron Corporation", Some(23700000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2022, 9, 30).unwrap(),
            share_of_fair_value: 0.73,
            holdings: &[("American Express Company", Some(20500000000.0)), ("Apple Inc.", Some(126500000000.0)), ("Bank of America Corporation", Some(31200000000.0)), ("The Coca-Cola Company", Some(22400000000.0)), ("Chevron Corporation", Some(24400000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(),
            share_of_fair_value: 0.75,
            holdings: &[("American Express Company", Some(22400000000.0)), ("Apple Inc.", Some(119000000000.0)), ("Bank of America Corporation", Some(34200000000.0)), ("The Coca-Cola Company", Some(25400000000.0)), ("Chevron Corporation", Some(30000000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2023, 3, 31).unwrap(),
            share_of_fair_value: 0.77,
            holdings: &[("American Express Company", Some(25000000000.0)), ("Apple Inc.", Some(151000000000.0)), ("Bank of America Corporation", Some(29500000000.0)), ("The Coca-Cola Company", Some(24800000000.0)), ("Chevron Corporation", Some(21600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2023, 6, 30).unwrap(),
            share_of_fair_value: 0.78,
            holdings: &[("American Express Company", Some(26400000000.0)), ("Apple Inc.", Some(177600000000.0)), ("Bank of America Corporation", Some(29600000000.0)), ("The Coca-Cola Company", Some(24100000000.0)), ("Chevron Corporation", Some(19400000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2023, 9, 30).unwrap(),
            share_of_fair_value: 0.78,
            holdings: &[("American Express Company", Some(22600000000.0)), ("Apple Inc.", Some(156800000000.0)), ("Bank of America Corporation", Some(28300000000.0)), ("The Coca-Cola Company", Some(22400000000.0)), ("Chevron Corporation", Some(18600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(),
            share_of_fair_value: 0.79,
            holdings: &[("American Express Company", Some(28400000000.0)), ("Apple Inc.", Some(174300000000.0)), ("Bank of America Corporation", Some(34800000000.0)), ("The Coca-Cola Company", Some(23600000000.0)), ("Chevron Corporation", Some(18800000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2024, 3, 31).unwrap(),
            share_of_fair_value: 0.75,
            holdings: &[("American Express Company", Some(34500000000.0)), ("Apple Inc.", Some(135400000000.0)), ("Bank of America Corporation", Some(39200000000.0)), ("The Coca-Cola Company", Some(24500000000.0)), ("Chevron Corporation", Some(19400000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2024, 6, 30).unwrap(),
            share_of_fair_value: 0.72,
            holdings: &[("American Express Company", Some(35100000000.0)), ("Apple Inc.", Some(84200000000.0)), ("Bank of America Corporation", Some(41100000000.0)), ("The Coca-Cola Company", Some(25500000000.0)), ("Chevron Corporation", Some(18600000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2024, 9, 30).unwrap(),
            share_of_fair_value: 0.7,
            holdings: &[("American Express Company", Some(41100000000.0)), ("Apple Inc.", Some(69900000000.0)), ("Bank of America Corporation", Some(31700000000.0)), ("The Coca-Cola Company", Some(28700000000.0)), ("Chevron Corporation", Some(17500000000.0))],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            share_of_fair_value: 0.71,
            holdings: &[("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None), ("Chevron Corporation", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2025, 3, 31).unwrap(),
            share_of_fair_value: 0.69,
            holdings: &[("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None), ("Chevron Corporation", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2025, 6, 30).unwrap(),
            share_of_fair_value: 0.67,
            holdings: &[("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None), ("Chevron Corporation", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 30).unwrap(),
            share_of_fair_value: 0.66,
            holdings: &[("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None), ("Chevron Corporation", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            share_of_fair_value: 0.65,
            holdings: &[("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None), ("Chevron Corporation", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            share_of_fair_value: 0.61,
            holdings: &[("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None), ("Chevron Corporation", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
            share_of_fair_value: 0.66,
            holdings: &[("Alphabet Inc.", None), ("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None)],
        },
        LargestHoldings {
            date: chrono::NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(),
            share_of_fair_value: 0.65,
            holdings: &[("Alphabet Inc.", None), ("American Express Company", None), ("Apple Inc.", None), ("Bank of America Corporation", None), ("The Coca-Cola Company", None)],
        },
    ];
    ALL
}

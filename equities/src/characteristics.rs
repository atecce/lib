//! A company's characteristics, the fundamentals the factor literature sorts
//! companies by (Fama and French, 1993, 2015): its size, book-to-market,
//! profitability and investment, at a date, from what it had filed by then.
//! Each is a property of one company (n = 1); where a company sits among
//! all of them that date is a `Distribution`'s question (n ≫ 1, computed in
//! batch and published as percentile breakpoints, small enough to send).

use chrono::NaiveDate;

use crate::listing::Report;

/// A company's characteristics at a date; None where its reports don't
/// give one (no book value yet, or book value negative for a ratio).
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Characteristics {
    /// Market value, in its listing's currency.
    pub size: Option<f64>,
    /// Book equity over market value: high is "value", low is "growth".
    pub book_to_market: Option<f64>,
    /// Operating income over the last year, over book equity: Fama and
    /// French's operating profitability, with operating income for revenue
    /// less its costs.
    pub profitability: Option<f64>,
    /// Total assets' growth over the year: how fast it's investing.
    pub investment: Option<f64>,
}

/// One of the characteristics, by name: what a sort is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Characteristic {
    Size,
    BookToMarket,
    Profitability,
    Investment,
}

impl Characteristic {
    /// Whether its factor is long the low end: investment's (CMA,
    /// conservative minus aggressive); the others are long the high end
    /// (HML, RMW), but size, whose SMB is long the small.
    pub fn low_minus_high(self) -> bool {
        matches!(self, Characteristic::Investment | Characteristic::Size)
    }
}

impl Characteristics {
    /// The one named, where it has it.
    pub fn get(&self, c: Characteristic) -> Option<f64> {
        match c {
            Characteristic::Size => self.size,
            Characteristic::BookToMarket => self.book_to_market,
            Characteristic::Profitability => self.profitability,
            Characteristic::Investment => self.investment,
        }
    }
}

/// The latest period of `item` in `period` ("pit", "12m") reported in a
/// filing made by `date`, as first reported: (period end, value).
pub fn known_at(reports: &[Report], item: &str, period: &str, date: NaiveDate) -> Option<(NaiveDate, f64)> {
    reports.iter()
        .filter(|r| r.item == item && r.period == period && r.filed_at <= date)
        .max_by(|a, b| (a.period_end, std::cmp::Reverse(a.filed_at)).cmp(&(b.period_end, std::cmp::Reverse(b.filed_at))))
        .map(|r| (r.period_end, r.value))
}

/// The value of `item` in `period` for the period ending about a year
/// before `end` (330 to 400 days), as first reported by `date`.
fn year_before(reports: &[Report], item: &str, period: &str, end: NaiveDate, date: NaiveDate) -> Option<f64> {
    reports.iter()
        .filter(|r| r.item == item && r.period == period && r.filed_at <= date)
        .filter(|r| (330..=400).contains(&(end - r.period_end).num_days()))
        .min_by_key(|r| (((end - r.period_end).num_days() - 365).abs(), r.filed_at))
        .map(|r| r.value)
}

/// `reports` (one company's, in the currency of `market_value`) as known on
/// `date`, with its market value that day.
pub fn characteristics(reports: &[Report], market_value: Option<f64>, date: NaiveDate) -> Characteristics {
    let book = known_at(reports, "StockholdersEquity", "pit", date).map(|(_, v)| v).filter(|b| *b > 0.0);
    let operating = known_at(reports, "OperatingIncome", "12m", date).map(|(_, v)| v);
    let investment = known_at(reports, "TotalAssets", "pit", date).and_then(|(end, now)| {
        let before = year_before(reports, "TotalAssets", "pit", end, date)?;
        (before > 0.0).then(|| now / before - 1.0)
    });
    let size = market_value.filter(|m| *m > 0.0);
    Characteristics {
        size,
        book_to_market: book.zip(size).map(|(b, m)| b / m),
        profitability: operating.zip(book).map(|(o, b)| o / b),
        investment,
    }
}

/// A characteristic across companies at a date: its percentile breakpoints,
/// the 0th to the 100th, so any company's value can be placed among them.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct Distribution {
    /// How many companies it's taken over.
    pub n: u32,
    /// The value at each percentile, 0 to 100 (101 of them), rising.
    pub breakpoints: Vec<f64>,
}

/// The distribution of `values` (finite ones; None with fewer than ten).
#[uniffi::export]
pub fn distribution(values: Vec<f64>) -> Option<Distribution> {
    let mut v: Vec<f64> = values.into_iter().filter(|x| x.is_finite()).collect();
    if v.len() < 10 { return None }
    v.sort_by(f64::total_cmp);
    let last = (v.len() - 1) as f64;
    let breakpoints = (0..=100).map(|p| {
        let at = last * p as f64 / 100.0;
        let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
        v[lo] + (v[hi] - v[lo]) * (at - lo as f64)
    }).collect();
    Some(Distribution { n: v.len() as u32, breakpoints })
}

/// Where `value` falls in `distribution`: its percentile, 0 to 100,
/// interpolated between breakpoints (0 below the lowest, 100 above the
/// highest).
#[uniffi::export]
pub fn percentile(distribution: &Distribution, value: f64) -> f64 {
    let b = &distribution.breakpoints;
    if b.is_empty() || value <= b[0] { return 0.0 }
    if value >= b[b.len() - 1] { return 100.0 }
    let i = b.partition_point(|x| *x <= value).max(1);
    let (lo, hi) = (b[i - 1], b[i]);
    let within = if hi > lo { (value - lo) / (hi - lo) } else { 0.0 };
    ((i - 1) as f64 + within) * 100.0 / (b.len() - 1) as f64
}

/// One date's cross-section: each characteristic's distribution across the
/// companies with it (size in dollars only, across currencies otherwise
/// incomparable). What the batch publishes, a few kilobytes a date.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct Breakpoints {
    /// The market day, YYYY-MM-DD.
    pub date: String,
    pub size: Option<Distribution>,
    pub book_to_market: Option<Distribution>,
    pub profitability: Option<Distribution>,
    pub investment: Option<Distribution>,
}

/// Where a company sits among the others on each characteristic: its
/// percentile, 0 to 100, where it and the breakpoints both have one.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Placement {
    pub size: Option<f64>,
    pub book_to_market: Option<f64>,
    pub profitability: Option<f64>,
    pub investment: Option<f64>,
}

/// `characteristics` among `breakpoints`.
#[uniffi::export]
pub fn place(characteristics: Characteristics, breakpoints: Breakpoints) -> Placement {
    let at = |d: &Option<Distribution>, v: Option<f64>| d.as_ref().zip(v).map(|(d, v)| percentile(d, v));
    Placement {
        size: at(&breakpoints.size, characteristics.size),
        book_to_market: at(&breakpoints.book_to_market, characteristics.book_to_market),
        profitability: at(&breakpoints.profitability, characteristics.profitability),
        investment: at(&breakpoints.investment, characteristics.investment),
    }
}

/// The published file: each date's breakpoints, oldest first.
pub fn write_breakpoints(all: &[Breakpoints]) -> String {
    serde_json::to_string(all).expect("breakpoints serialize")
}

/// The published file read back; empty if it isn't one.
#[uniffi::export]
pub fn read_breakpoints(file: String) -> Vec<Breakpoints> {
    serde_json::from_str(&file).unwrap_or_default()
}

/// A company's characteristics from the latest points of its series, as an
/// app has them (its market value, book equity, the year's operating income,
/// total assets): the latest of each, and total assets about a year before
/// their latest, for investment. Times are seconds since 1970.
#[uniffi::export]
pub fn characteristics_from_series(market_value: Vec<crate::measures::Observation>, book: Vec<crate::measures::Observation>,
                                   operating_income: Vec<crate::measures::Observation>,
                                   total_assets: Vec<crate::measures::Observation>) -> Characteristics {
    let last = |s: &[crate::measures::Observation]| s.iter().max_by(|a, b| a.time.total_cmp(&b.time)).map(|o| (o.time, o.value));
    let size = last(&market_value).map(|(_, v)| v).filter(|v| *v > 0.0);
    let book = last(&book).map(|(_, v)| v).filter(|v| *v > 0.0);
    let operating = last(&operating_income).map(|(_, v)| v);
    let investment = last(&total_assets).and_then(|(t, now)| {
        let year = 365.0 * 86_400.0;
        let before = total_assets.iter()
            .filter(|o| (330.0 * 86_400.0..=400.0 * 86_400.0).contains(&(t - o.time)))
            .min_by(|a, b| ((t - a.time) - year).abs().total_cmp(&((t - b.time) - year).abs()))?;
        (before.value > 0.0).then(|| now / before.value - 1.0)
    });
    Characteristics {
        size,
        book_to_market: book.zip(size).map(|(b, m)| b / m),
        profitability: operating.zip(book).map(|(o, b)| o / b),
        investment,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file round-trips, and a company is placed among its breakpoints.
    #[test]
    fn publishes_and_places() {
        use crate::measures::Observation;
        let d = |lo: f64| distribution((0..=100).map(|x| lo + x as f64).collect());
        let b = Breakpoints { date: "2026-11-27".into(), size: d(0.0), book_to_market: d(0.0), profitability: None, investment: d(0.0) };
        let back = read_breakpoints(write_breakpoints(&[b.clone()]));
        assert_eq!(back, vec![b.clone()]);
        let day = 86_400.0;
        let c = characteristics_from_series(
            vec![Observation { time: 400.0 * day, value: 200.0 }],
            vec![Observation { time: 380.0 * day, value: 50.0 }],
            vec![Observation { time: 380.0 * day, value: 10.0 }],
            vec![Observation { time: 15.0 * day, value: 100.0 }, Observation { time: 380.0 * day, value: 120.0 }],
        );
        assert_eq!((c.book_to_market, c.profitability), (Some(0.25), Some(0.2)));
        assert!((c.investment.unwrap() - 0.2).abs() < 1e-12);
        let p = place(c, b);
        assert_eq!(p.profitability, None);   // no breakpoints for it
        assert!((p.size.unwrap() - 100.0).abs() < 1e-9);   // 200, above every breakpoint
        assert!((p.investment.unwrap() - 0.2).abs() < 1e-9);
    }

    fn report(item: &str, period: &str, end: (i32, u32, u32), filed: (i32, u32, u32), value: f64) -> Report {
        Report {
            item: item.into(), period: period.into(), period_end: NaiveDate::from_ymd_opt(end.0, end.1, end.2).unwrap(),
            currency: "USD".into(), value, filed_at: NaiveDate::from_ymd_opt(filed.0, filed.1, filed.2).unwrap(),
            accession: "a".into(),
        }
    }

    #[test]
    fn as_known_on_the_day() {
        let reports = vec![
            report("StockholdersEquity", "pit", (2024, 12, 31), (2025, 2, 10), 50.0),
            report("TotalAssets", "pit", (2023, 12, 31), (2024, 2, 10), 100.0),
            report("TotalAssets", "pit", (2024, 12, 31), (2025, 2, 10), 120.0),
            report("OperatingIncome", "12m", (2024, 12, 31), (2025, 2, 10), 10.0),
            // Filed after the date asked about: not yet known.
            report("StockholdersEquity", "pit", (2025, 3, 31), (2025, 5, 1), 999.0),
        ];
        let c = characteristics(&reports, Some(200.0), NaiveDate::from_ymd_opt(2025, 3, 31).unwrap());
        assert_eq!(c.size, Some(200.0));
        assert_eq!(c.book_to_market, Some(0.25));
        assert_eq!(c.profitability, Some(0.2));
        assert!((c.investment.unwrap() - 0.2).abs() < 1e-12);
        // Before the 10-K was filed, nothing of it is known.
        let early = characteristics(&reports, Some(200.0), NaiveDate::from_ymd_opt(2025, 1, 31).unwrap());
        assert_eq!((early.book_to_market, early.profitability), (None, None));
    }

    #[test]
    fn places_a_value_among_the_rest() {
        let d = distribution((1..=101).map(|x| x as f64).collect()).unwrap();
        assert_eq!(d.n, 101);
        assert_eq!(d.breakpoints[50], 51.0);   // the median
        assert!((percentile(&d, 51.0) - 50.0).abs() < 1e-9);
        assert!((percentile(&d, 76.5) - 75.5).abs() < 1e-9);
        assert_eq!((percentile(&d, -5.0), percentile(&d, 500.0)), (0.0, 100.0));
        assert!(distribution(vec![1.0, 2.0]).is_none());
    }
}

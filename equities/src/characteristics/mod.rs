//! A company's characteristics, the fundamentals the factor literature sorts
//! companies by (Fama and French, 1993, 2015): its size, book-to-market,
//! profitability and investment, at a date, from what it had filed by then.
//! Each is a property of one company (n = 1); where a company sits among
//! all of them that date is a `Distribution`'s question (n ≫ 1, computed in
//! batch and published as percentile breakpoints, small enough to send).
//!
//! A characteristic is any statistic of a company at a date; these are the
//! ones a sort is tried on. Whether one earns its place is whether it
//! predicts what the valuation models don't (Ohlson's other information:
//! abnormal earnings beyond what this year's foretell). Revenue per
//! megawatt is one to try, for the companies that state their power
//! (crate::energy): few yet, so optional, and its distribution taken over
//! them alone.
//!
//! **One file a characteristic.** Each file here but this one defines
//! `pub const DEFS: &[Def]`: a key, which end its factor is long, whether
//! its distribution is in dollars only, and how it's computed from a
//! `Context` (the company's reports, its market value, its power, the day).
//! build/characteristics.rs makes each file a module and lists their
//! definitions (`defs()`), so a new characteristic is a new file and
//! nothing else: the batch publishes its distribution (`Breakpoints::over`),
//! `place` places it, and it reads back from `Characteristics::value`,
//! `Breakpoints::get` and `Placement::value` by its key (in `others`, and
//! the published JSON's own key). The nine first ones keep their named
//! fields (the published JSON's and the apps' Characteristics, Breakpoints
//! and Placement) for a release.

use std::collections::HashMap;

use chrono::NaiveDate;

use crate::listing::Report;

include!(concat!(env!("OUT_DIR"), "/characteristics.rs"));

pub use interest::interest_for_year_ending;
pub use power::{power_known_at, revenue_for_year_ending, Power};

/// A characteristic's definition (one file's `DEFS`).
#[derive(Clone, Copy, Debug)]
pub struct Def {
    /// Its name: the published JSON's key, `others`' key.
    pub key: &'static str,
    /// Whether its factor is long the low end (investment's CMA, size's
    /// SMB, interest a megawatt-hour's); the others are long the high.
    pub low_minus_high: bool,
    /// Its distribution in dollars only (across currencies incomparable).
    pub usd_only: bool,
    /// Its value for a company at a date, where it has one.
    pub compute: fn(&Context) -> Option<f64>,
}

/// Every characteristic's definition, by key.
pub fn defs() -> Vec<&'static Def> {
    let mut all: Vec<&'static Def> = MODULES.iter().flat_map(|m| m.iter()).collect();
    all.sort_by_key(|d| d.key);
    all
}

/// The definition of `key`.
pub fn def(key: &str) -> Option<&'static Def> { MODULES.iter().flat_map(|m| m.iter()).find(|d| d.key == key) }

/// What a characteristic is computed from: one company's reports (in the
/// currency of its market value) as known on `date`, its market value that
/// day, its power as known that day, and the revenue and interest expense
/// of the twelve months to a given day (by default from its reports, and
/// lib's own reading of its interest).
pub struct Context<'a> {
    pub ticker: &'a str,
    pub date: NaiveDate,
    pub reports: &'a [Report],
    pub market_value: Option<f64>,
    pub power: Power,
    pub revenue_for: Box<dyn Fn(NaiveDate) -> Option<f64> + 'a>,
    pub interest_for: Box<dyn Fn(NaiveDate) -> Option<f64> + 'a>,
}

impl<'a> Context<'a> {
    /// `ticker`'s (its power known from crate::energy; none for "").
    pub fn new(ticker: &'a str, reports: &'a [Report], market_value: Option<f64>, date: NaiveDate) -> Self {
        Context {
            ticker, date, reports, market_value,
            power: if ticker.is_empty() { Power::default() } else { power_known_at(ticker, date) },
            revenue_for: Box::new(move |end| revenue_for_year_ending(reports, end, date)),
            interest_for: Box::new(move |end| interest_for_year_ending(ticker, reports, end, date)),
        }
    }
    /// With the revenue of the twelve months to a day from elsewhere.
    pub fn with_revenue_for(mut self, f: impl Fn(NaiveDate) -> Option<f64> + 'a) -> Self { self.revenue_for = Box::new(f); self }
    /// With the interest expense of the twelve months to a day from elsewhere.
    pub fn with_interest_for(mut self, f: impl Fn(NaiveDate) -> Option<f64> + 'a) -> Self { self.interest_for = Box::new(f); self }
    /// Market value, where positive.
    pub fn size(&self) -> Option<f64> { self.market_value.filter(|m| *m > 0.0) }
    /// Book equity as known on the day, where positive.
    pub fn book(&self) -> Option<f64> { known_at(self.reports, "StockholdersEquity", "pit", self.date).map(|(_, v)| v).filter(|b| *b > 0.0) }
}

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
    /// The last year's revenue per megawatt of capacity it has active (a
    /// neocloud's, a miner's: CoreWeave's active power, IREN's): dollars a
    /// year per MW. Only where it states its power (power.rs).
    pub revenue_per_mw_capacity: Option<f64>,
    /// The last year's revenue per megawatt it drew on average (a year's
    /// MWh over its hours, as a sustainability report states them: the
    /// hyperscalers'). The draw serves all it does, so all its revenue.
    pub revenue_per_mw_drawn: Option<f64>,
    /// The interest it paid a megawatt-hour it drew (interest.rs).
    pub interest_per_mwh_drawn: Option<f64>,
    /// The interest it paid a megawatt-hour its active capacity could draw
    /// in a year (interest.rs).
    pub interest_per_mwh_capacity: Option<f64>,
    /// Interest per MWh over revenue per MWh (interest.rs).
    pub interest_share_of_revenue: Option<f64>,
    /// The characteristics defined after these, by key.
    pub others: HashMap<String, f64>,
}

impl Characteristics {
    /// A company's every characteristic (`defs()`) from its context.
    pub fn at(context: &Context) -> Self {
        let mut c = Characteristics::default();
        for d in defs() { c.set(d.key, (d.compute)(context)) }
        c
    }

    /// The one named `key`, where it has it.
    pub fn value(&self, key: &str) -> Option<f64> {
        match key {
            "size" => self.size,
            "book_to_market" => self.book_to_market,
            "profitability" => self.profitability,
            "investment" => self.investment,
            "revenue_per_mw_capacity" => self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => self.interest_share_of_revenue,
            _ => self.others.get(key).copied(),
        }
    }

    /// Sets the one named `key` (None clears it).
    pub fn set(&mut self, key: &str, value: Option<f64>) {
        let named = match key {
            "size" => &mut self.size,
            "book_to_market" => &mut self.book_to_market,
            "profitability" => &mut self.profitability,
            "investment" => &mut self.investment,
            "revenue_per_mw_capacity" => &mut self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => &mut self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => &mut self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => &mut self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => &mut self.interest_share_of_revenue,
            _ => {
                match value { Some(v) => { self.others.insert(key.to_string(), v); } None => { self.others.remove(key); } }
                return;
            }
        };
        *named = value;
    }

    /// The one named, where it has it.
    pub fn get(&self, c: Characteristic) -> Option<f64> { self.value(c.key()) }

    /// With the characteristics of one file's `defs` computed from
    /// `context`, the rest kept.
    fn with_defs(mut self, defs: &[Def], context: &Context) -> Self {
        for d in defs { self.set(d.key, (d.compute)(context)) }
        self
    }

    /// With its revenue per megawatt (power.rs), where it states its power,
    /// as known on `date`, the revenue of the twelve months to the power's
    /// own day from `revenue_for(day)`.
    pub fn with_power(self, ticker: &str, date: NaiveDate, revenue_for: impl Fn(NaiveDate) -> Option<f64>) -> Self {
        let context = Context::new(ticker, &[], None, date).with_revenue_for(revenue_for);
        self.with_defs(power::DEFS, &context)
    }

    /// With its interest a megawatt-hour and its share of revenue
    /// (interest.rs), where it states its power, as known on `date`.
    pub fn with_interest(self, ticker: &str, date: NaiveDate, revenue_for: impl Fn(NaiveDate) -> Option<f64>,
                         interest_for: impl Fn(NaiveDate) -> Option<f64>) -> Self {
        let context = Context::new(ticker, &[], None, date).with_revenue_for(revenue_for).with_interest_for(interest_for);
        self.with_defs(interest::DEFS, &context)
    }
}

/// One of the first characteristics, by name: what a sort is on. (A later
/// one is its key: `def`.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Characteristic {
    Size,
    BookToMarket,
    Profitability,
    Investment,
    RevenuePerMwCapacity,
    RevenuePerMwDrawn,
    InterestPerMwhDrawn,
    InterestPerMwhCapacity,
    InterestShareOfRevenue,
}

impl Characteristic {
    /// Its key (its definition's).
    pub fn key(self) -> &'static str {
        match self {
            Characteristic::Size => "size",
            Characteristic::BookToMarket => "book_to_market",
            Characteristic::Profitability => "profitability",
            Characteristic::Investment => "investment",
            Characteristic::RevenuePerMwCapacity => "revenue_per_mw_capacity",
            Characteristic::RevenuePerMwDrawn => "revenue_per_mw_drawn",
            Characteristic::InterestPerMwhDrawn => "interest_per_mwh_drawn",
            Characteristic::InterestPerMwhCapacity => "interest_per_mwh_capacity",
            Characteristic::InterestShareOfRevenue => "interest_share_of_revenue",
        }
    }

    /// Whether its factor is long the low end (its definition's).
    pub fn low_minus_high(self) -> bool { def(self.key()).is_some_and(|d| d.low_minus_high) }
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
pub(crate) fn year_before(reports: &[Report], item: &str, period: &str, end: NaiveDate, date: NaiveDate) -> Option<f64> {
    reports.iter()
        .filter(|r| r.item == item && r.period == period && r.filed_at <= date)
        .filter(|r| (330..=400).contains(&(end - r.period_end).num_days()))
        .min_by_key(|r| (((end - r.period_end).num_days() - 365).abs(), r.filed_at))
        .map(|r| r.value)
}

/// `reports` (one company's, in the currency of `market_value`) as known on
/// `date`, with its market value that day: the characteristics that need
/// no ticker (no power known, so none of power's).
pub fn characteristics(reports: &[Report], market_value: Option<f64>, date: NaiveDate) -> Characteristics {
    Characteristics::at(&Context::new("", reports, market_value, date))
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
/// incomparable). What the batch publishes, a few kilobytes a date: the
/// named ones in their order, then `others` by key, each its own key.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, uniffi::Record)]
pub struct Breakpoints {
    /// The market day, YYYY-MM-DD.
    pub date: String,
    pub size: Option<Distribution>,
    pub book_to_market: Option<Distribution>,
    pub profitability: Option<Distribution>,
    pub investment: Option<Distribution>,
    /// Over the companies that state their power alone (absent from a file
    /// published before them).
    #[serde(default)]
    pub revenue_per_mw_capacity: Option<Distribution>,
    #[serde(default)]
    pub revenue_per_mw_drawn: Option<Distribution>,
    #[serde(default)]
    pub interest_per_mwh_drawn: Option<Distribution>,
    #[serde(default)]
    pub interest_per_mwh_capacity: Option<Distribution>,
    #[serde(default)]
    pub interest_share_of_revenue: Option<Distribution>,
    /// The characteristics defined after these, by key.
    #[serde(flatten)]
    pub others: HashMap<String, Distribution>,
}

impl serde::Serialize for Breakpoints {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut others: Vec<(&String, &Distribution)> = self.others.iter().collect();
        others.sort_by(|a, b| a.0.cmp(b.0));
        let mut m = s.serialize_map(Some(10 + others.len()))?;
        m.serialize_entry("date", &self.date)?;
        m.serialize_entry("size", &self.size)?;
        m.serialize_entry("book_to_market", &self.book_to_market)?;
        m.serialize_entry("profitability", &self.profitability)?;
        m.serialize_entry("investment", &self.investment)?;
        m.serialize_entry("revenue_per_mw_capacity", &self.revenue_per_mw_capacity)?;
        m.serialize_entry("revenue_per_mw_drawn", &self.revenue_per_mw_drawn)?;
        m.serialize_entry("interest_per_mwh_drawn", &self.interest_per_mwh_drawn)?;
        m.serialize_entry("interest_per_mwh_capacity", &self.interest_per_mwh_capacity)?;
        m.serialize_entry("interest_share_of_revenue", &self.interest_share_of_revenue)?;
        for (k, v) in others { m.serialize_entry(k, v)? }
        m.end()
    }
}

impl Breakpoints {
    /// A date's, none yet.
    pub fn new(date: impl Into<String>) -> Self {
        Breakpoints {
            date: date.into(), size: None, book_to_market: None, profitability: None, investment: None,
            revenue_per_mw_capacity: None, revenue_per_mw_drawn: None, interest_per_mwh_drawn: None,
            interest_per_mwh_capacity: None, interest_share_of_revenue: None, others: HashMap::new(),
        }
    }

    /// The distribution of the one named `key`.
    pub fn get(&self, key: &str) -> Option<&Distribution> {
        match key {
            "size" => self.size.as_ref(),
            "book_to_market" => self.book_to_market.as_ref(),
            "profitability" => self.profitability.as_ref(),
            "investment" => self.investment.as_ref(),
            "revenue_per_mw_capacity" => self.revenue_per_mw_capacity.as_ref(),
            "revenue_per_mw_drawn" => self.revenue_per_mw_drawn.as_ref(),
            "interest_per_mwh_drawn" => self.interest_per_mwh_drawn.as_ref(),
            "interest_per_mwh_capacity" => self.interest_per_mwh_capacity.as_ref(),
            "interest_share_of_revenue" => self.interest_share_of_revenue.as_ref(),
            _ => self.others.get(key),
        }
    }

    /// Sets the distribution of the one named `key` (None clears it).
    pub fn set(&mut self, key: &str, d: Option<Distribution>) {
        let named = match key {
            "size" => &mut self.size,
            "book_to_market" => &mut self.book_to_market,
            "profitability" => &mut self.profitability,
            "investment" => &mut self.investment,
            "revenue_per_mw_capacity" => &mut self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => &mut self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => &mut self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => &mut self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => &mut self.interest_share_of_revenue,
            _ => {
                match d { Some(d) => { self.others.insert(key.to_string(), d); } None => { self.others.remove(key); } }
                return;
            }
        };
        *named = d;
    }

    /// A date's cross-section from each company's characteristics, the
    /// flag whether it's in dollars: every characteristic's distribution
    /// (`defs()`), a dollars-only one over the dollar companies alone.
    pub fn over(date: impl Into<String>, companies: &[(Characteristics, bool)]) -> Self {
        let mut b = Breakpoints::new(date);
        for d in defs() {
            b.set(d.key, distribution(companies.iter().filter(|(_, usd)| *usd || !d.usd_only).filter_map(|(c, _)| c.value(d.key)).collect()));
        }
        b
    }
}

/// Where a company sits among the others on each characteristic: its
/// percentile, 0 to 100, where it and the breakpoints both have one.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Placement {
    pub size: Option<f64>,
    pub book_to_market: Option<f64>,
    pub profitability: Option<f64>,
    pub investment: Option<f64>,
    pub revenue_per_mw_capacity: Option<f64>,
    pub revenue_per_mw_drawn: Option<f64>,
    pub interest_per_mwh_drawn: Option<f64>,
    pub interest_per_mwh_capacity: Option<f64>,
    pub interest_share_of_revenue: Option<f64>,
    /// The characteristics defined after these, by key.
    pub others: HashMap<String, f64>,
}

impl Placement {
    /// The percentile of the one named `key`.
    pub fn value(&self, key: &str) -> Option<f64> {
        match key {
            "size" => self.size,
            "book_to_market" => self.book_to_market,
            "profitability" => self.profitability,
            "investment" => self.investment,
            "revenue_per_mw_capacity" => self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => self.interest_share_of_revenue,
            _ => self.others.get(key).copied(),
        }
    }

    fn set(&mut self, key: &str, value: Option<f64>) {
        let named = match key {
            "size" => &mut self.size,
            "book_to_market" => &mut self.book_to_market,
            "profitability" => &mut self.profitability,
            "investment" => &mut self.investment,
            "revenue_per_mw_capacity" => &mut self.revenue_per_mw_capacity,
            "revenue_per_mw_drawn" => &mut self.revenue_per_mw_drawn,
            "interest_per_mwh_drawn" => &mut self.interest_per_mwh_drawn,
            "interest_per_mwh_capacity" => &mut self.interest_per_mwh_capacity,
            "interest_share_of_revenue" => &mut self.interest_share_of_revenue,
            _ => {
                if let Some(v) = value { self.others.insert(key.to_string(), v); }
                return;
            }
        };
        *named = value;
    }
}

/// `characteristics` among `breakpoints`: every characteristic (`defs()`).
#[uniffi::export]
pub fn place(characteristics: Characteristics, breakpoints: Breakpoints) -> Placement {
    let mut p = Placement::default();
    for d in defs() {
        p.set(d.key, breakpoints.get(d.key).zip(characteristics.value(d.key)).map(|(b, v)| percentile(b, v)));
    }
    p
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
        ..Default::default()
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
        let mut b = Breakpoints::new("2026-11-27");
        b.size = d(0.0);
        b.book_to_market = d(0.0);
        b.investment = d(0.0);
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

    /// The registry: every file's definitions, keys unique, the nine
    /// first ones among them with their directions; and the published JSON
    /// as before (the named keys in their order, nulls written), a later
    /// characteristic its own key after them, sorted, read back into
    /// `others`.
    #[test]
    fn registry_and_published_form() {
        let keys: Vec<&str> = defs().iter().map(|d| d.key).collect();
        let mut unique = keys.clone();
        unique.dedup();
        assert_eq!(keys, unique, "a key defined twice");
        for c in [Characteristic::Size, Characteristic::BookToMarket, Characteristic::Profitability, Characteristic::Investment,
                  Characteristic::RevenuePerMwCapacity, Characteristic::RevenuePerMwDrawn, Characteristic::InterestPerMwhDrawn,
                  Characteristic::InterestPerMwhCapacity, Characteristic::InterestShareOfRevenue] {
            assert!(def(c.key()).is_some(), "{c:?} undefined");
        }
        assert!(Characteristic::Investment.low_minus_high() && Characteristic::Size.low_minus_high());
        assert!(!Characteristic::BookToMarket.low_minus_high() && !Characteristic::Profitability.low_minus_high());
        let one = Distribution { n: 10, breakpoints: vec![1.0] };
        let mut b = Breakpoints::new("2026-12-24");
        b.size = Some(one.clone());
        assert_eq!(write_breakpoints(&[b.clone()]),
            r#"[{"date":"2026-12-24","size":{"n":10,"breakpoints":[1.0]},"book_to_market":null,"profitability":null,"investment":null,"revenue_per_mw_capacity":null,"revenue_per_mw_drawn":null,"interest_per_mwh_drawn":null,"interest_per_mwh_capacity":null,"interest_share_of_revenue":null}]"#);
        b.set("zz_later", Some(one.clone()));
        b.set("aa_later", Some(one.clone()));
        let text = write_breakpoints(&[b.clone()]);
        assert!(text.ends_with(r#""interest_share_of_revenue":null,"aa_later":{"n":10,"breakpoints":[1.0]},"zz_later":{"n":10,"breakpoints":[1.0]}}]"#), "{text}");
        assert_eq!(read_breakpoints(text), vec![b]);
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

    /// The loader's way (every definition from one context) gives what the
    /// old way gave: characteristics, then with_power, then with_interest,
    /// over the same revenue and interest.
    #[test]
    fn at_matches_the_old_composition() {
        use chrono::Datelike;
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let reports = vec![
            report("StockholdersEquity", "pit", (2026, 6, 30), (2026, 8, 10), 50.0),
            report("OperatingIncome", "12m", (2026, 6, 30), (2026, 8, 10), 10.0),
        ];
        let revenue = |end: NaiveDate| match (end.year(), end.month()) { (2026, 9) => Some(10e9), _ => None };
        let interest = |end: NaiveDate| match (end.year(), end.month()) { (2026, 9) => Some(2e9), _ => None };
        let date = day(2026, 12, 1);
        let old = characteristics(&reports, Some(200.0), date).with_power("CRWV", date, revenue).with_interest("CRWV", date, revenue, interest);
        let new = Characteristics::at(&Context::new("CRWV", &reports, Some(200.0), date).with_revenue_for(revenue).with_interest_for(interest));
        assert_eq!(old, new);
        assert!(new.revenue_per_mw_capacity.is_some() && new.interest_share_of_revenue == Some(0.2));
    }

    /// Revenue per megawatt, as known on the day: CoreWeave's on its active
    /// capacity (1.7 GW at 30 September 2026, known six weeks on), and
    /// Alphabet's on its data centers' draw (2025's 4.8 GW, known six months
    /// on), each over the revenue of the year to the power's own day; and
    /// not before they're known. A file published before them reads back
    /// without them.
    #[test]
    fn revenue_per_megawatt() {
        use chrono::Datelike;
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        // Revenue known only for the year to the day asked: 10 at 30
        // September 2026, 4 at 31 December 2025.
        let revenue = |end: NaiveDate| match (end.year(), end.month()) { (2026, 9) => Some(10e9), (2025, 12) => Some(400e9), (2026, 6) => Some(8e9), _ => None };
        let c = Characteristics::default().with_power("CRWV", day(2026, 12, 1), revenue);
        assert!((c.revenue_per_mw_capacity.unwrap() - 10e9 / 1_700.0).abs() < 1.0);
        assert_eq!(Characteristics::default().with_power("CRWV", day(2026, 10, 15), revenue).revenue_per_mw_capacity, Some(8e9 / 1_500.0));
        let g = Characteristics::default().with_power("GOOGL", day(2026, 7, 1), revenue);
        assert!((g.revenue_per_mw_drawn.unwrap() - 400e9 / (42_415_800.0 / 8_760.0)).abs() < 1e3, "{g:?}");
        assert_eq!(Characteristics::default().with_power("KO", day(2026, 7, 1), revenue).revenue_per_mw_drawn, None);
        // Ten companies state a year's draw: enough for a distribution.
        let drawn = ["GOOGL", "MSFT", "ORCL", "AAPL", "META", "EQIX", "DLR", "MU", "TXN", "GFS"].iter()
            .filter(|t| power_known_at(t, day(2026, 12, 23)).drawn.is_some()).count();
        assert!(drawn >= 10, "{drawn}");
        let old = r#"[{"date":"2026-01-02","size":null,"book_to_market":null,"profitability":null,"investment":null}]"#;
        assert_eq!(read_breakpoints(old.into()).len(), 1);
    }

    /// Interest a megawatt-hour, by the same day rule as revenue per MW:
    /// CoreWeave's interest over its active capacity's possible MWh, the
    /// year to the capacity's quarter; Alphabet's over its data centers'
    /// drawn MWh; the share of revenue over the same year; none without
    /// power, nor without interest filed.
    #[test]
    fn interest_per_megawatt_hour() {
        use chrono::Datelike;
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let revenue = |end: NaiveDate| match (end.year(), end.month()) { (2026, 9) => Some(10e9), (2025, 12) => Some(400e9), _ => None };
        let interest = |end: NaiveDate| match (end.year(), end.month()) { (2026, 9) => Some(2e9), (2025, 12) => Some(4e9), _ => None };
        let c = Characteristics::default().with_interest("CRWV", day(2026, 12, 1), revenue, interest);
        assert!((c.interest_per_mwh_capacity.unwrap() - 2e9 / (1_700.0 * 8_760.0)).abs() < 1e-6, "{c:?}");
        assert_eq!(c.interest_share_of_revenue, Some(0.2));
        let g = Characteristics::default().with_interest("GOOGL", day(2026, 7, 1), revenue, interest);
        assert!((g.interest_per_mwh_drawn.unwrap() - 4e9 / 42_415_800.0).abs() < 1e-6, "{g:?}");
        assert_eq!(g.interest_share_of_revenue, Some(0.01));
        // No power stated: none, whatever its interest.
        let ko = Characteristics::default().with_interest("KO", day(2026, 7, 1), revenue, interest);
        assert_eq!((ko.interest_per_mwh_drawn, ko.interest_per_mwh_capacity, ko.interest_share_of_revenue), (None, None, None));
        // Power, but no interest filed: none, not zero.
        let none = Characteristics::default().with_interest("GOOGL", day(2026, 7, 1), revenue, |_| None);
        assert_eq!((none.interest_per_mwh_drawn, none.interest_share_of_revenue), (None, None));
        assert!(Characteristic::InterestPerMwhDrawn.low_minus_high());
        let old = r#"[{"date":"2026-01-02","size":null,"book_to_market":null,"profitability":null,"investment":null,"revenue_per_mw_drawn":null}]"#;
        assert_eq!(read_breakpoints(old.into())[0].interest_per_mwh_drawn, None);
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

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
    /// The last year's revenue per megawatt of capacity it has active (a
    /// neocloud's, a miner's: CoreWeave's active power, IREN's): dollars a
    /// year per MW. Only where it states its power (`with_power`).
    pub revenue_per_mw_capacity: Option<f64>,
    /// The last year's revenue per megawatt it drew on average (a year's
    /// MWh over its hours, as a sustainability report states them: the
    /// hyperscalers'). The draw serves all it does, so all its revenue.
    pub revenue_per_mw_drawn: Option<f64>,
    /// The interest it paid a megawatt-hour it drew: the year's interest
    /// expense over the year's MWh (average draw × 8,760 hours), the same
    /// year as the draw (`with_interest`). What its creditors take of each
    /// unit of electricity it turns into revenue.
    pub interest_per_mwh_drawn: Option<f64>,
    /// The interest it paid a megawatt-hour its active capacity could draw
    /// in a year (capacity × 8,760 hours): a neocloud's, a miner's, which
    /// state capacity, not draw; the year to the capacity's quarter.
    pub interest_per_mwh_capacity: Option<f64>,
    /// Interest per MWh over revenue per MWh: its interest coverage in
    /// physical terms. The megawatt-hours cancel, so it's the year's
    /// interest over the year's revenue, but taken only where power is
    /// known and over the power's own year (drawn where stated, else
    /// capacity), so a sort on it is among the physical companies alone.
    pub interest_share_of_revenue: Option<f64>,
}

/// One of the characteristics, by name: what a sort is on.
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
    /// Whether its factor is long the low end: investment's (CMA,
    /// conservative minus aggressive); the others are long the high end
    /// (HML, RMW), but size, whose SMB is long the small, and interest a
    /// megawatt-hour, long the lightly indebted (the hypothesis Hayek's
    /// reading of a long, borrowed structure gives; untested).
    pub fn low_minus_high(self) -> bool {
        matches!(self, Characteristic::Investment | Characteristic::Size | Characteristic::InterestPerMwhDrawn
                     | Characteristic::InterestPerMwhCapacity | Characteristic::InterestShareOfRevenue)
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
            Characteristic::RevenuePerMwCapacity => self.revenue_per_mw_capacity,
            Characteristic::RevenuePerMwDrawn => self.revenue_per_mw_drawn,
            Characteristic::InterestPerMwhDrawn => self.interest_per_mwh_drawn,
            Characteristic::InterestPerMwhCapacity => self.interest_per_mwh_capacity,
            Characteristic::InterestShareOfRevenue => self.interest_share_of_revenue,
        }
    }
}

/// How long after a power reading's period it's public: a results
/// release's capacity some six weeks after its quarter, a sustainability
/// report's year of draw some six months after it (they don't record when
/// they were published, so a reading counts as known only this long after).
const CAPACITY_KNOWN_AFTER_DAYS: i64 = 45;
const DRAW_KNOWN_AFTER_DAYS: i64 = 180;

/// A company's power as known on a date, each with the day it's of: its
/// active capacity at a quarter's end (MW), and its average draw over a
/// year (MW), that year's last day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Power {
    pub capacity: Option<(NaiveDate, f64)>,
    pub drawn: Option<(NaiveDate, f64)>,
}

/// `ticker`'s power as known on `date` (crate::energy): its latest active
/// capacity and its latest year's average draw (its data centers' where it
/// states them apart, else all it drew).
pub fn power_known_at(ticker: &str, date: NaiveDate) -> Power {
    let Some((readings, _)) = crate::energy::of(ticker) else { return Power::default() };
    let known = |r: &crate::energy::Reading, lag: i64| (date - r.to).num_days() >= lag;
    let capacity = readings.iter()
        .filter(|r| r.capacity_mw.is_some() && r.scope.ends_with("active") && known(r, CAPACITY_KNOWN_AFTER_DAYS))
        .max_by_key(|r| r.to).and_then(|r| Some((r.to, r.capacity_mw?)));
    let years: Vec<_> = readings.iter().filter(|r| r.drawn_mw.is_some() && (r.to - r.from).num_days() >= 360 && known(r, DRAW_KNOWN_AFTER_DAYS)).collect();
    let pick = years.iter().filter(|r| r.scope == "data centers").max_by_key(|r| r.to)
        .or_else(|| years.iter().max_by_key(|r| r.to));
    Power { capacity, drawn: pick.and_then(|r| Some((r.to, r.drawn_mw?))) }
}

impl Characteristics {
    /// With its revenue per megawatt, where it states its power, as known on
    /// `date`: the revenue of the twelve months to the power's own day
    /// (`revenue_for(day)`), so a year's draw is set against that year's
    /// revenue, not a later one's (a fast grower's latest revenue over an
    /// older year's power would flatter it), and a quarter's capacity
    /// against the year to that quarter.
    pub fn with_power(mut self, ticker: &str, date: NaiveDate, revenue_for: impl Fn(NaiveDate) -> Option<f64>) -> Self {
        let p = power_known_at(ticker, date);
        let per = |x: Option<(NaiveDate, f64)>| x.and_then(|(day, mw)| Some(revenue_for(day)? / Some(mw).filter(|m| *m > 0.0)?));
        self.revenue_per_mw_capacity = per(p.capacity);
        self.revenue_per_mw_drawn = per(p.drawn);
        self
    }

    /// With its interest a megawatt-hour, where it states its power, as
    /// known on `date`, by the same rule as `with_power`: the interest
    /// expense of the twelve months to the power's own day
    /// (`interest_for(day)`), over that year's megawatt-hours (a year's
    /// average draw, or active capacity, × 8,760); and its share of revenue
    /// over the same year (drawn where stated, else capacity). A company
    /// with no interest expense filed has none (not zero: unstated isn't
    /// nothing).
    ///
    /// Scored as a forecast, under equities::forecasts' rules, it would be
    /// registered before any outcome with its spec fixed: the sign of its
    /// coefficient on next year's excess return on equity (Ohlson's
    /// abnormal earnings, beyond ω times this year's) across the companies
    /// with power known at each 10-K, one observation per fiscal year,
    /// only outcomes after the registration, at least twenty before it's
    /// judged, |t| > 3 the bar. Not registered: that's the user's call.
    pub fn with_interest(mut self, ticker: &str, date: NaiveDate, revenue_for: impl Fn(NaiveDate) -> Option<f64>,
                         interest_for: impl Fn(NaiveDate) -> Option<f64>) -> Self {
        const HOURS: f64 = 8_760.0;
        let p = power_known_at(ticker, date);
        let per_mwh = |x: Option<(NaiveDate, f64)>| x.and_then(|(day, mw)| Some(interest_for(day)? / (Some(mw).filter(|m| *m > 0.0)? * HOURS)));
        self.interest_per_mwh_drawn = per_mwh(p.drawn);
        self.interest_per_mwh_capacity = per_mwh(p.capacity);
        self.interest_share_of_revenue = p.drawn.or(p.capacity)
            .and_then(|(day, _)| Some(interest_for(day)? / revenue_for(day).filter(|r| *r > 0.0)?));
        self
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
        ..Default::default()
    }
}

/// The revenue of the twelve months ending about `end` (within six weeks:
/// fiscal years end where they end), as first reported in a filing made by
/// `date` (for `Characteristics::with_power`).
pub fn revenue_for_year_ending(reports: &[Report], end: NaiveDate, date: NaiveDate) -> Option<f64> {
    reports.iter()
        .filter(|r| r.item == "Revenue" && r.period == "12m" && r.filed_at <= date && (r.period_end - end).num_days().abs() <= 45)
        .min_by_key(|r| ((r.period_end - end).num_days().abs(), r.filed_at))
        .map(|r| r.value)
}

/// The interest expense of the twelve months ending about `end`, as known
/// by `date` (for `Characteristics::with_interest`): a report's
/// InterestExpense filed by then, else lib's own reading
/// (companies::interest_expense: the statements', or a company's note)
/// for a fiscal year that ended at least 75 days before `date`, a 10-K's
/// usual lag, its filing day not kept.
pub fn interest_for_year_ending(ticker: &str, reports: &[Report], end: NaiveDate, date: NaiveDate) -> Option<f64> {
    reports.iter()
        .filter(|r| r.item == "InterestExpense" && r.period == "12m" && r.filed_at <= date && (r.period_end - end).num_days().abs() <= 45)
        .min_by_key(|r| ((r.period_end - end).num_days().abs(), r.filed_at))
        .map(|r| r.value.abs())
        .or_else(|| crate::companies::interest_expense(ticker).into_iter()
            .filter(|r| r.1 == crate::Period::TwelveMonths && (r.0 - end).num_days().abs() <= 45 && r.0 + chrono::Duration::days(75) <= date)
            .min_by_key(|r| (r.0 - end).num_days().abs())
            .map(|r| r.2))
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
        revenue_per_mw_capacity: at(&breakpoints.revenue_per_mw_capacity, characteristics.revenue_per_mw_capacity),
        revenue_per_mw_drawn: at(&breakpoints.revenue_per_mw_drawn, characteristics.revenue_per_mw_drawn),
        interest_per_mwh_drawn: at(&breakpoints.interest_per_mwh_drawn, characteristics.interest_per_mwh_drawn),
        interest_per_mwh_capacity: at(&breakpoints.interest_per_mwh_capacity, characteristics.interest_per_mwh_capacity),
        interest_share_of_revenue: at(&breakpoints.interest_share_of_revenue, characteristics.interest_share_of_revenue),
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
        let b = Breakpoints { date: "2026-11-27".into(), size: d(0.0), book_to_market: d(0.0), profitability: None, investment: d(0.0),
                              revenue_per_mw_capacity: None, revenue_per_mw_drawn: None,
                              interest_per_mwh_drawn: None, interest_per_mwh_capacity: None, interest_share_of_revenue: None };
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

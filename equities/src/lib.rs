uniffi::setup_scaffolding!();

/// Counts its arguments, for the array `impl_reported!` returns.
#[macro_export]
#[doc(hidden)]
macro_rules! count_items {
    () => { 0 };
    ($head:ident $($tail:ident)*) => { 1 + $crate::count_items!($($tail)*) };
}

/// A statement's line items as `Reported` values, each from a field or a
/// method (a total computed from its parts). Used by the company modules.
#[macro_export]
#[doc(hidden)]
macro_rules! impl_reported {
    ($name:ident, [ $($variant:ident => $kind:ident $source:ident),* $(,)? ]) => {
        impl $name {
            /// Each item it reports: a field's or method's value, an
            /// Option's where the filing has the line.
            pub fn reported(&self) -> Vec<$crate::item::Reported> {
                let mut out = Vec::new();
                $(
                    if let Some(val) = impl_reported!(@val self, $kind $source) {
                        out.push($crate::item::Reported {
                            ticker: $crate::Statement::ticker(self),
                            date: self.date,
                            p: $crate::Statement::period(self),
                            item: $crate::item::Item::$variant,
                            currency: $crate::Currency::USD,
                            val,
                            filing: None,
                            derived: false,
                        });
                    }
                )*
                out
            }
        }
    };

    (@val $self:ident, field $source:ident) => { Some($self.$source) };
    (@val $self:ident, method $source:ident) => { Some($self.$source()) };
    (@val $self:ident, option $source:ident) => { $self.$source };
    (@val $self:ident, optional $source:ident) => { $self.$source() };
}

pub mod companies;
/// A filed statement's figures as data: element, member, wording, value.
pub mod lines;
/// The focus companies, the same few figures for each.
pub mod focus;
/// Forecasts registered before their outcomes, and their scoring.
pub mod forecasts;
pub mod hardware;
pub mod vehicles;
/// Who has committed money to whom for compute, hosting, power and chips.
pub mod commitments;
/// The clouds side by side: their segments and capex, a quarter at a time.
pub mod clouds;
/// The software-as-a-service companies, a quarter at a time, beside them.
pub mod saas;
pub mod energy;
pub mod breakdown;
pub mod banking;
pub mod disclosures;
pub mod attention;
pub mod captive;
pub mod capital_gains;
pub mod characteristics;
pub mod company;
pub mod issuer;
pub use issuer::Issuer;
pub mod statements;
pub mod prices;
pub mod reports;
pub mod returns;
pub mod measures;
pub mod metrics;
pub mod names;
pub mod item;
pub mod ixbrl;
pub mod events;
pub mod html;
pub mod keybase;
pub mod labor;
pub mod law;
pub mod learn;
pub mod learning;
pub mod leases;
pub mod ledger;
pub mod valuation;
pub mod models;
pub mod listing;
pub mod local;
pub mod holdings;
/// The companies a text names, by the SEC's list (the news's registry).
pub mod mentions;
/// A company's people, modeled on daemon::Daemon: a genealogy across time.
pub mod person;
/// A basket of long and short positions measured: Σ, w, wᵀΣw, wᵀβ.
pub mod basket;
pub mod lots;
pub mod lru;
/// Named regexes shared with lib's Perl (src/patterns/*.txt, perl/Patterns.pm).
pub mod patterns;
pub mod schema;
pub mod rent;
pub mod schedule;
pub mod store;
pub mod tax;
pub mod sources;
pub mod treasury;

use std::str::FromStr;

use crate::item::Item;
use crate::item::Reported;

use chrono::NaiveDate;


/// The currency a value is reported in. Filers outside the US report in their
/// own currency (TSMC in New Taiwan dollars), sometimes with a US dollar
/// convenience translation of the latest year alongside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, uniffi::Enum)]
pub enum Currency {
    USD,
    TWD,
    EUR,
    GBP,
    JPY,
    CNY,
}

impl FromStr for Currency {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "USD" => Ok(Currency::USD),
            "TWD" => Ok(Currency::TWD),
            "EUR" => Ok(Currency::EUR),
            "GBP" => Ok(Currency::GBP),
            "JPY" => Ok(Currency::JPY),
            "CNY" => Ok(Currency::CNY),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// A listing's ticker symbol, e.g. "NVDA", "BRK-B", "7203.T". Any symbol is
/// accepted. A ticker is a listing, not a company: which company it lists is
/// its issuer (`Issuer`: a CIK, from the SEC's ticker map, `edgar::Cache::cik`;
/// an EDINET or MOPS code), and the company modules are found by issuer.
///
/// Stored inline so it stays `Copy`; `Ticker::new` for constants.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ticker {
    len: u8,
    bytes: [u8; Ticker::MAX_LEN],
}

impl Ticker {
    const MAX_LEN: usize = 10;

    /// For constants. Panics (at compile time, in a const) on anything that
    /// `from_str` would reject.
    pub const fn new(symbol: &str) -> Ticker {
        match Ticker::parse(symbol) {
            Some(t) => t,
            None => panic!("invalid ticker symbol"),
        }
    }

    /// Up to 10 letters, digits, '.' or '-', stored upper case.
    const fn parse(symbol: &str) -> Option<Ticker> {
        let s = symbol.as_bytes();
        if s.is_empty() || s.len() > Ticker::MAX_LEN {
            return None;
        }
        let mut bytes = [0u8; Ticker::MAX_LEN];
        let mut i = 0;
        while i < s.len() {
            let b = s[i].to_ascii_uppercase();
            if !(b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'.' || b == b'-') {
                return None;
            }
            bytes[i] = b;
            i += 1;
        }
        Some(Ticker { len: s.len() as u8, bytes })
    }

    pub fn as_str(&self) -> &str {
        // Only ASCII is ever stored.
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap()
    }

}

// Across the FFI (uniffi), so the records the apps and the server share
// can hold them as they are: a ticker as its symbol, a date as days since
// 1970-01-01 (as the protos count days).
uniffi::custom_type!(Ticker, String, {
    lower: |t| t.as_str().to_string(),
    try_lift: |s| Ticker::parse(&s).ok_or_else(|| uniffi::deps::anyhow::anyhow!("not a ticker: {}", s)),
});

fn epoch() -> NaiveDate {
    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()
}

uniffi::custom_type!(NaiveDate, i32, {
    remote,
    lower: |d| (d - epoch()).num_days() as i32,
    try_lift: |n| epoch().checked_add_signed(chrono::Duration::days(n as i64))
        .ok_or_else(|| uniffi::deps::anyhow::anyhow!("not a day: {}", n)),
});

impl FromStr for Ticker {
    type Err = TickerError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ticker::parse(s.trim()).ok_or(TickerError::InvalidSymbol)
    }
}

#[derive(Debug)]
pub enum TickerError {
    InvalidSymbol,
}

impl std::fmt::Display for Ticker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Debug for Ticker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl serde::Serialize for Ticker {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, uniffi::Enum)]
pub enum Period {
    ThreeMonths,
    SixMonths,
    NineMonths,
    TwelveMonths,
    PointInTime,
}

impl std::fmt::Display for Period {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Period::ThreeMonths => "3m",
            Period::SixMonths => "6m",
            Period::NineMonths => "9m",
            Period::TwelveMonths => "12m",
            Period::PointInTime => "pit",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for Period {
    type Err = PeriodError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();

        let lower = trimmed.to_lowercase();
        // EDGAR writes "3 Months Ended", company reports write "Three Months Ended".
        // For fiscal calendars counted in weeks, EDGAR rounds to whole months:
        // PepsiCo's 36-week year to date is "8 Months Ended", so any count of
        // months maps to the nearest quarter boundary.
        if let Some(months) = MONTHS.captures(&lower).and_then(|c| c[1].parse::<u32>().ok()) {
            // Only lengths a quarter, half or year rounds to; anything else
            // (a one-month stub period after an acquisition) is not a quarter.
            match months {
                3 => Ok(Period::ThreeMonths),
                5..=6 => Ok(Period::SixMonths),
                8..=9 => Ok(Period::NineMonths),
                12..=13 => Ok(Period::TwelveMonths),
                _ => Err(PeriodError::InvalidPeriod),
            }
        }
        else if lower.contains("three months") { Ok(Period::ThreeMonths) }
        else if lower.contains("six months") { Ok(Period::SixMonths) }
        else if lower.contains("nine months") { Ok(Period::NineMonths) }
        else if lower.contains("year ended") || lower.contains("annual") || lower.contains("twelve months") { Ok(Period::TwelveMonths) }
        // Retailers and others on 52/53-week years count in weeks: PepsiCo's
        // quarters are 12, 12, 12 and 16 weeks ("24 Weeks Ended" is its first half).
        else if let Some(weeks) = WEEKS.captures(&lower).and_then(|c| c[1].parse::<u32>().ok()) {
            match weeks {
                12..=14 | 16..=17 => Ok(Period::ThreeMonths),
                24..=27 => Ok(Period::SixMonths),
                36..=40 => Ok(Period::NineMonths),
                52..=53 => Ok(Period::TwelveMonths),
                _ => Err(PeriodError::InvalidPeriod),
            }
        }
        else { Err(PeriodError::InvalidPeriod) }
    }
}

static MONTHS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\b(\d{1,2}) months?\b").unwrap()
});

static WEEKS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\b(\d{1,2}) weeks? ended").unwrap()
});

#[derive(Debug, uniffi::Error)]
pub enum PeriodError {
    InvalidPeriod,
}

pub trait Statement {
    fn ticker(&self) -> Ticker;
    fn period(&self) -> Period;
}

pub trait Reader {
    fn process_balance_sheet(&mut self) -> Result<Vec<Reported>, Box<dyn std::error::Error>>;
    fn process_income_statement(&mut self) -> Result<Vec<Reported>, Box<dyn std::error::Error>>;
}


/// What every balance sheet has: assets, and the claims on them.
pub trait BalanceSheet {
    fn total_assets(&self) -> f64;
    fn total_liabilities(&self) -> f64;
}

/// A balance sheet split into current and non-current, as most industrial
/// companies present it (insurers and banks don't: Berkshire's is
/// unclassified).
pub trait ClassifiedBalanceSheet: BalanceSheet {
    fn total_current_assets(&self) -> f64;
    fn total_current_liabilities(&self) -> f64;
}

/// What every income statement arrives at.
pub trait IncomeStatement {
    fn income_before_income_tax(&self) -> f64;
    fn net_income(&self) -> f64;
}

/// Income from operations: what the business earns before interest, other
/// income and tax. Three in four companies in Postgres report it (423 of
/// 562 with net income, period ends since 2024), many without a gross
/// profit above it: Alphabet and Meta list cost of revenues among their
/// costs and expenses, and utilities and railroads do the same. Banks and
/// insurers (Goldman Sachs, Berkshire) mostly don't report it.
pub trait OperatingIncomeStatement: IncomeStatement {
    fn operating_income(&self) -> f64;
}

/// The multi-step form: gross profit, then operating expenses, then
/// operating income, which is their difference
/// (`gross_profit() - total_operating_expenses()`). About one company in
/// three presents all of it (204 of 562); gross profit is mostly a goods
/// business's subtotal.
pub trait MultiStepIncomeStatement: OperatingIncomeStatement {
    fn gross_profit(&self) -> f64;
    fn total_operating_expenses(&self) -> f64;
}

/// The three sections of a cash flow statement; the change in cash is their
/// sum (plus currency effects, where a company reports them).
pub trait CashFlowStatement {
    fn net_cash_from_operating_activities(&self) -> f64;
    fn net_cash_from_investing_activities(&self) -> f64;
    fn net_cash_from_financing_activities(&self) -> f64;
    fn change_in_cash(&self) -> f64 {
        self.net_cash_from_operating_activities()
            + self.net_cash_from_investing_activities()
            + self.net_cash_from_financing_activities()
    }
}

/// A fiscal year from a 10-K filed before XBRL: what the 10-K itself said,
/// in millions of dollars (its five-year table, balance sheet, or statement
/// of shareholders' equity), so as known when it was filed. Apple's and
/// NVIDIA's `BEFORE_XBRL`.
pub struct Annual {
    pub year_end: NaiveDate,
    pub net_income: f64,
    pub equity: f64,
    /// The year before's equity as this 10-K shows it. Restatements make it
    /// differ from the year before's own 10-K: options backdating (Apple's
    /// 2006, NVIDIA's 2007), Apple's iPhone revenue recognition in 2010,
    /// NVIDIA's 2002 audit committee review.
    pub prior_equity: Option<f64>,
    /// Millions of shares: on the 10-K's cover, or outstanding at the year
    /// end (in that day's shares, before later splits).
    pub shares: f64,
    /// The filing it comes from, in the EDGAR cache as the full submission.
    pub accession: &'static str,
}

pub(crate) const fn annual(y: i32, m: u32, d: u32, net_income: f64, equity: f64, prior_equity: Option<f64>, shares: f64, accession: &'static str) -> Annual {
    Annual { year_end: NaiveDate::from_ymd_opt(y, m, d).unwrap(), net_income, equity, prior_equity, shares, accession }
}


/// Share counts at the scale their statement actually uses.
///
/// Headers often misstate it: McDonald's pages say only "$ in Millions"
/// over share counts in millions, Berkshire's "In Millions" over counts in
/// units. But basic EPS times basic weighted shares is net income (to within
/// noncontrolling interests and rounding), in every column. Where that
/// product is consistently off by a power of 1,000, the shares are rescaled
/// by it. Columns with EPS under 10 cents are too coarse to tell.
pub fn calibrate_shares(items: &mut [Reported]) {
    use std::collections::HashMap;
    use crate::item::Unit;

    let mut columns: HashMap<(NaiveDate, Period, Currency), [Option<f64>; 3]> = HashMap::new();
    for it in items.iter() {
        let slot = match it.item {
            Item::NetIncome => 0,
            Item::EarningsPerShareBasic => 1,
            Item::WeightedAverageSharesBasic => 2,
            _ => continue,
        };
        columns.entry((it.date, it.p, it.currency)).or_default()[slot] = Some(it.val);
    }

    let mut powers = Vec::new();
    for [ni, eps, shares] in columns.into_values() {
        let (Some(ni), Some(eps), Some(shares)) = (ni, eps, shares) else { continue };
        if eps.abs() < 0.10 || shares <= 0.0 { continue; }
        let ratio = ni / (eps * shares);
        if ratio <= 0.0 { continue; }
        let power = (ratio.log10() / 3.0).round() as i32;
        if (ratio / 1000f64.powi(power) - 1.0).abs() < 0.25 {
            powers.push(power);
        }
    }
    let Some(&power) = powers.first() else { return };
    if power == 0 || powers.iter().any(|&p| p != power) { return; }
    let factor = 1000f64.powi(power);
    for it in items.iter_mut().filter(|it| it.item.unit() == Unit::Shares) {
        it.val *= factor;
    }
}

/// The expense lines as positive amounts. Many filers present costs in
/// parentheses, and their statements' values come out negative: cost of
/// revenue for 36 companies (Boeing, Lockheed Martin, Danaher, NXP), R&D for
/// 15 (Arm, ASML, NXP), total operating expenses for 11. In this
/// vocabulary these lines are expenses, always positive, so their
/// magnitudes are kept. Before `derive_quarters`, so a quarter derived from
/// year-to-date totals subtracts like from like.
pub fn expenses_positive(items: &mut [Reported]) {
    for it in items.iter_mut().filter(|it| matches!(it.item,
        Item::CostOfRevenue | Item::ResearchAndDevelopment | Item::SalesGeneralAndAdministrative | Item::TotalOperatingExpenses)) {
        it.val = it.val.abs();
    }
}

/// Fill in three-month values that were not reported, from year-to-date
/// totals: Q2 = 6m - 3m, Q3 = 9m - 6m, Q4 = 12m - 9m, where the shorter
/// total ends about a quarter earlier (75 to 125 days: PepsiCo's fourth
/// quarter is 16 weeks). Annual reports only give twelve-month
/// figures (so every Q4 is derived), and 10-Q cash flow statements only give
/// year-to-date figures (so cash flow Q2-Q4 are derived). Reported
/// three-month values are never replaced. When a value was reported more than
/// once (restatements), the last one wins, matching how later writes
/// overwrite earlier ones downstream.
pub fn derive_quarters(items: &mut Vec<Reported>) {
    use std::collections::HashMap;

    let mut latest: HashMap<(Ticker, Item, Currency, Period, NaiveDate), f64> = HashMap::new();
    // The filing each latest value came from: a derived quarter's is its total's.
    let mut filing_of: HashMap<(Ticker, Item, Currency, Period, NaiveDate), Option<crate::item::Filed>> = HashMap::new();
    for it in items.iter() {
        latest.insert((it.ticker, it.item, it.currency, it.p, it.date), it.val);
        filing_of.insert((it.ticker, it.item, it.currency, it.p, it.date), it.filing.clone());
    }

    let previous = |p: Period| match p {
        Period::SixMonths => Some(Period::ThreeMonths),
        Period::NineMonths => Some(Period::SixMonths),
        Period::TwelveMonths => Some(Period::NineMonths),
        _ => None,
    };

    // Derived values with the period they came from: a fiscal year change can
    // derive the same quarter twice (ADM's 2012 transition reports both July-
    // December and the calendar year), and the shorter period wins.
    let mut derived: HashMap<(Ticker, Item, Currency, NaiveDate), (Period, f64)> = HashMap::new();
    for (&(ticker, item, currency, p, date), &total) in &latest {
        let Some(prev_p) = previous(p) else { continue };
        // A year's average share count or EPS minus nine months' is no quarter's.
        if item.unit() != crate::item::Unit::Money { continue; }
        if latest.contains_key(&(ticker, item, currency, Period::ThreeMonths, date)) {
            continue;
        }
        // Where two earlier periods fall in the window (a fiscal year change,
        // as ADM's in 2012), the one nearest a quarter back, so the result does
        // not depend on the map's iteration order.
        let prev = latest.iter()
            .filter(|((t, i, c, pp, d), _)| {
                *t == ticker && *i == item && *c == currency && *pp == prev_p && (75..=125).contains(&(date - *d).num_days())
            })
            .min_by_key(|((_, _, _, _, d), _)| ((date - *d).num_days().abs_diff(91), *d));
        if let Some((_, prev_total)) = prev {
            let entry = derived.entry((ticker, item, currency, date)).or_insert((p, total - prev_total));
            if p < entry.0 { *entry = (p, total - prev_total); }
        }
    }

    let mut derived: Vec<_> = derived.into_iter().collect();
    derived.sort_by_key(|((t, i, c, d), _)| (t.to_string(), *i, *c, *d));
    items.extend(derived.into_iter().map(|((ticker, item, currency, date), (p, val))| Reported {
        ticker, date, p: Period::ThreeMonths, item, currency, val,
        filing: filing_of.get(&(ticker, item, currency, p, date)).cloned().flatten(),
        derived: true,
    }));
}

#[cfg(test)]
mod ticker_tests {
    use super::Ticker;

    #[test]
    fn parse() {
        assert_eq!("ko".parse::<Ticker>().unwrap(), Ticker::new("KO"));
        assert_eq!("BRK-B".parse::<Ticker>().unwrap().as_str(), "BRK-B");
        assert_eq!(Ticker::new("NVDA").to_string(), "NVDA");
        assert!("".parse::<Ticker>().is_err());
        assert!("TOOLONGSYMBOL".parse::<Ticker>().is_err());
        assert!("A B".parse::<Ticker>().is_err());
    }
}

#[cfg(test)]
mod period_tests {
    use super::Period;

    #[test]
    fn weeks() {
        assert_eq!("12 Weeks Ended".parse::<Period>().unwrap(), Period::ThreeMonths);
        assert_eq!("24 Weeks Ended".parse::<Period>().unwrap(), Period::SixMonths);
        assert_eq!("36 Weeks Ended".parse::<Period>().unwrap(), Period::NineMonths);
        assert_eq!("53 Weeks Ended".parse::<Period>().unwrap(), Period::TwelveMonths);
        assert_eq!("3 Months Ended".parse::<Period>().unwrap(), Period::ThreeMonths);
        assert_eq!("5 Months Ended".parse::<Period>().unwrap(), Period::SixMonths);
        assert_eq!("8 Months Ended".parse::<Period>().unwrap(), Period::NineMonths);
        assert_eq!("12 Months Ended".parse::<Period>().unwrap(), Period::TwelveMonths);
        assert_eq!("Nine Months Ended".parse::<Period>().unwrap(), Period::NineMonths);
        assert!("2 Months Ended".parse::<Period>().is_err());
        assert!("0 Months Ended".parse::<Period>().is_err());
        assert!("4 Weeks Ended".parse::<Period>().is_err());
    }
}

/// Treat period end dates less than a week apart, within one company, as the
/// same date: the one from the filing read last. Companies on 52/53-week
/// years date the same quarter differently from filing to filing (Ciena:
/// "Oct. 31, 2018" in one, "Nov. 03, 2018" in the next), which would chart
/// the quarter twice. No two quarters end within a week of each other.
pub fn merge_nearby_dates(items: &mut [Reported]) {
    use std::collections::HashMap;
    const WITHIN_DAYS: i64 = 7;

    // Each company's dates, in the order they were read, so a later filing's
    // date becomes the one its cluster keeps.
    // Share counts are dated by the cover page, not a period: never merged.
    let merged = |it: &Reported| it.item != crate::item::Item::SharesOutstanding;
    let mut order: HashMap<Ticker, Vec<NaiveDate>> = HashMap::new();
    for it in items.iter().filter(|it| merged(it)) {
        let dates = order.entry(it.ticker).or_default();
        dates.retain(|d| *d != it.date);
        dates.push(it.date);
    }

    let mut canonical: HashMap<(Ticker, NaiveDate), NaiveDate> = HashMap::new();
    for (ticker, dates) in order {
        let mut sorted = dates.clone();
        sorted.sort();
        // Clusters of dates each within a week of the previous one.
        let mut clusters: Vec<Vec<NaiveDate>> = Vec::new();
        for d in sorted {
            match clusters.last_mut() {
                Some(c) if (d - *c.last().unwrap()).num_days() < WITHIN_DAYS => c.push(d),
                _ => clusters.push(vec![d]),
            }
        }
        let last_read = |c: &Vec<NaiveDate>| *dates.iter().rev().find(|d| c.contains(d)).unwrap();
        for c in &clusters {
            let keep = last_read(c);
            for d in c {
                canonical.insert((ticker, *d), keep);
            }
        }
    }
    for it in items.iter_mut().filter(|it| merged(it)) {
        it.date = canonical[&(it.ticker, it.date)];
    }
}

/// Book value per share at each cover page's date: the latest stockholders'
/// equity reported by then (a balance sheet's date is before its filing's
/// cover), in its currency, over the shares outstanding on the cover. Only
/// what was public on that date: no later restatement reaches back.
pub fn book_value_per_share(items: &[Reported]) -> Vec<Reported> {
    use crate::item::Item::{BookValuePerShare, SharesOutstanding, StockholdersEquity};
    let mut out = Vec::new();
    let mut tickers: Vec<Ticker> = items.iter().map(|i| i.ticker).collect();
    tickers.sort_by_key(|t| t.as_str().to_string());
    tickers.dedup();
    for ticker in tickers {
        // Equity as first reported for each date: items come in filing order,
        // and a later filing's restatement was not public on earlier covers.
        let mut equity: Vec<&Reported> = Vec::new();
        for i in items.iter().filter(|i| i.ticker == ticker && i.item == StockholdersEquity && i.p == Period::PointInTime) {
            if !equity.iter().any(|e| e.date == i.date && e.currency == i.currency) {
                equity.push(i);
            }
        }
        equity.sort_by_key(|i| i.date);
        for shares in items.iter().filter(|i| i.ticker == ticker && i.item == SharesOutstanding && i.val > 0.0) {
            // Each currency the company reports equity in (Toyota: yen).
            let mut currencies: Vec<Currency> = equity.iter().map(|e| e.currency).collect();
            currencies.dedup();
            for currency in currencies {
                let Some(e) = equity.iter().rev().find(|e| e.currency == currency && e.date <= shares.date) else { continue };
                // A balance sheet more than a year old is not this cover's.
                if (shares.date - e.date).num_days() > 400 { continue; }
                out.push(Reported { ticker, date: shares.date, p: Period::PointInTime, item: BookValuePerShare, currency, val: e.val / shares.val, filing: shares.filing.clone(), derived: true });
            }
        }
    }
    out
}

/// A bank's revenue, where it prints no total: net interest income plus
/// noninterest income, for each period that has both and no Revenue (in
/// the same currency), marked derived, from the filing of its net interest
/// income. Banks that state a total (net revenues) keep theirs.
pub fn derive_bank_revenue(items: &mut Vec<crate::item::Reported>) {
    use crate::item::Reported;
    use std::collections::HashMap;
    let key = |r: &Reported| (r.ticker, r.date, r.p, r.currency);
    let has_revenue: std::collections::HashSet<_> = items.iter().filter(|r| r.item == Item::Revenue).map(key).collect();
    let mut nii: HashMap<_, &Reported> = HashMap::new();
    let mut non: HashMap<_, f64> = HashMap::new();
    for r in items.iter() {
        match r.item {
            Item::NetInterestIncome => { nii.entry(key(r)).or_insert(r); }
            Item::NoninterestIncome => { non.entry(key(r)).or_insert(r.val); }
            _ => {}
        }
    }
    let derived: Vec<Reported> = nii.iter()
        .filter(|(k, _)| !has_revenue.contains(*k))
        .filter_map(|(k, n)| non.get(k).map(|o| Reported { item: Item::Revenue, val: n.val + o, derived: true, ..(*n).clone() }))
        .collect();
    items.extend(derived);
}

#[cfg(test)]
mod bank_revenue_tests {
    use crate::item::{Item, Reported};
    use crate::{Currency, Period, Ticker};

    fn r(item: Item, date: &str, val: f64) -> Reported {
        Reported { ticker: Ticker::new("BANK"), date: date.parse().unwrap(), p: Period::ThreeMonths, item,
                   currency: Currency::USD, val, filing: None, derived: false }
    }

    /// Invented: a quarter with both incomes and no total gets their sum; a
    /// quarter with a total keeps it; one income alone gives nothing.
    #[test]
    fn revenue_is_the_two_incomes_where_no_total_is_printed() {
        let mut items = vec![
            r(Item::NetInterestIncome, "2025-03-31", 300.0), r(Item::NoninterestIncome, "2025-03-31", 200.0),
            r(Item::NetInterestIncome, "2025-06-30", 310.0), r(Item::NoninterestIncome, "2025-06-30", 190.0),
            r(Item::Revenue, "2025-06-30", 480.0),
            r(Item::NetInterestIncome, "2025-09-30", 320.0),
        ];
        super::derive_bank_revenue(&mut items);
        let revenue: Vec<(String, f64, bool)> = items.iter().filter(|i| i.item == Item::Revenue)
            .map(|i| (i.date.to_string(), i.val, i.derived)).collect();
        assert_eq!(revenue.len(), 2);
        assert!(revenue.contains(&("2025-03-31".into(), 500.0, true)));
        assert!(revenue.contains(&("2025-06-30".into(), 480.0, false)));
    }
}

/// Net income where a filing states only the consolidated figure
/// (ProfitLoss, minority interests included) and not the parent's: that
/// figure, marked derived, so return on equity and earnings yield still
/// have one. Where the parent's is stated, it stands.
pub fn derive_net_income(items: &mut Vec<crate::item::Reported>) {
    let key = |r: &crate::item::Reported| (r.ticker, r.date, r.p, r.currency);
    let have: std::collections::HashSet<_> = items.iter().filter(|r| r.item == Item::NetIncome).map(key).collect();
    let mut seen = std::collections::HashSet::new();
    let derived: Vec<_> = items.iter()
        .filter(|r| r.item == Item::ProfitLoss && !have.contains(&key(r)) && seen.insert(key(r)))
        .map(|r| crate::item::Reported { item: Item::NetIncome, derived: true, ..r.clone() })
        .collect();
    items.extend(derived);
}

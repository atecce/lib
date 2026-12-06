//! Market values from daily closes (the caller's: tiingo's cache) and what filings had
//! reported by each day: market cap and price-to-book, and the two flows that
//! explain it, return on equity and earnings yield:
//!
//! ```text
//! price-to-book = return on equity / earnings yield
//! ```
//!
//! (profit over book equity, and profit over market cap). A company earning
//! more on its book equity than the market's earnings yield trades above book.
//!
//! Each day uses only what was public then: the shares on the latest cover
//! page filed on or before it (or dated, when its filing isn't known), and equity as first reported. Between a split
//! and the next cover page, the cover's count is multiplied by the split, so
//! the count matches the price.

use chrono::NaiveDate;

use crate::item::{Item, Reported};
use stats::Series;
use crate::{Currency, Period, Ticker};

/// One trading day of a listing: what was known that day, as the server
/// stores it and the apps keep it (one record for both, across the FFI).
/// The ratios are computed from these, never stored: `price_to_book`,
/// `return_on_equity`, `earnings_yield`, `fair_price_to_book`,
/// `model_premium`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Market {
    pub ticker: Ticker,
    pub date: NaiveDate,
    pub currency: Currency,
    /// As traded that day.
    pub close: f64,
    pub market_cap: f64,
    /// Stockholders' equity, the latest known that day, in `currency`.
    pub book: Option<f64>,
    /// Net income over the last four quarters known that day.
    pub income: Option<f64>,
    /// Stockholders' equity averaged over those four quarters (at their end
    /// and a year before; or at their end alone, without the year before).
    pub average_book: Option<f64>,
    /// The model's inputs (VALUATION.md 2): the cost of equity that day
    /// (the 10-year Treasury yield plus EQUITY_PREMIUM), and the persistence
    /// of the company's excess return as estimated from its annual reports
    /// filed by then.
    pub cost_of_equity: Option<f64>,
    pub persistence: Option<f64>,
}

#[uniffi::export]
impl Market {
    /// Market cap over book value, where book value is positive.
    pub fn price_to_book(&self) -> Option<f64> {
        self.book.filter(|b| *b > 0.0).map(|b| self.market_cap / b)
    }

    /// The four quarters' net income over average equity, where that's
    /// positive.
    pub fn return_on_equity(&self) -> Option<f64> {
        let (income, average) = (self.income?, self.average_book?);
        (average > 0.0).then(|| income / average)
    }

    /// The four quarters' net income over market cap: the inverse of the
    /// price-to-earnings ratio.
    pub fn earnings_yield(&self) -> Option<f64> {
        self.income.map(|i| i / self.market_cap)
    }

    /// The price-to-book Ohlson's model gives from the return on equity,
    /// the cost of equity and the persistence, where it's positive.
    pub fn fair_price_to_book(&self) -> Option<f64> {
        ohlson_price_to_book(self.return_on_equity()?, self.cost_of_equity?, self.persistence?).filter(|f| *f > 0.0)
    }

    /// The market's price-to-book over the model's, less 1.
    pub fn model_premium(&self) -> Option<f64> {
        Some(self.price_to_book()? / self.fair_price_to_book()? - 1.0)
    }
}

/// How many of the company's shares one traded share represents, for US
/// depositary shares. When a foreign company splits its shares, the US price
/// may not move: the ratio changes instead (and Tiingo records no split).
/// Toyota's (TM) were 2 ordinary shares until its 5-for-1 split on
/// 2021-10-01, then 10; Honda's (HMC) 1 until its 3-for-1 split on
/// 2023-10-01, then 3; TSMC's (TSM) 5. Checked against each price series
/// around the split.
fn shares_per_listed(ticker: Ticker, date: NaiveDate) -> f64 {
    depositary_ratios(ticker).iter().rev()
        .find(|(from, _)| from.parse::<NaiveDate>().is_ok_and(|f| f <= date))
        .map_or(1.0, |(_, n)| *n)
}

/// How many of the company's shares one listed share represents, from each
/// date it changed: empty for an ordinary listing (always 1). TSMC's have
/// always been 5 common shares.
pub fn depositary_ratios(ticker: Ticker) -> &'static [(&'static str, f64)] {
    match ticker.as_str() {
        "TM" => &[("1900-01-01", 2.0), ("2021-10-01", 10.0)],
        "HMC" => &[("1900-01-01", 1.0), ("2023-10-01", 3.0)],
        "TSM" => &[("1900-01-01", 5.0)],
        _ => &[],
    }
}

/// The day a figure became public: its filing's date when known, else the
/// date it is as of. A 20-F's cover counts the shares on December 31 but
/// is filed in April; a quarter's balance sheet is filed weeks after it.
fn known(r: &Reported) -> NaiveDate {
    r.filing.as_ref().map_or(r.date, |f| f.filed.max(r.date))
}

/// First-reported values of a point-in-time item, by date, oldest first.
fn as_first_reported(items: &[Reported], ticker: Ticker, item: Item) -> Vec<&Reported> {
    first_reported(items, ticker, item, Period::PointInTime)
}

fn first_reported(items: &[Reported], ticker: Ticker, item: Item, period: Period) -> Vec<&Reported> {
    let mut out: Vec<&Reported> = Vec::new();
    for i in items.iter().filter(|i| i.ticker == ticker && i.item == item && i.p == period) {
        if !out.iter().any(|o| o.date == i.date && o.currency == i.currency) {
            out.push(i);
        }
    }
    out.sort_by_key(|i| i.date);
    out
}

/// Net income over the four quarters ending at each quarter end, in dollars,
/// from quarters as first reported (a fiscal year's fourth quarter derived
/// from the year less nine months). Where four quarters within a year are
/// not there, a twelve-month figure ending that day.
fn trailing_net_income(items: &[Reported], ticker: Ticker) -> Vec<(NaiveDate, f64)> {
    let quarters: Vec<&Reported> = first_reported(items, ticker, Item::NetIncome, Period::ThreeMonths)
        .into_iter().filter(|q| q.currency == Currency::USD).collect();
    let years: Vec<&Reported> = first_reported(items, ticker, Item::NetIncome, Period::TwelveMonths)
        .into_iter().filter(|y| y.currency == Currency::USD).collect();
    let mut ends: Vec<NaiveDate> = quarters.iter().map(|q| q.date).chain(years.iter().map(|y| y.date)).collect();
    ends.sort();
    ends.dedup();
    let mut out = Vec::new();
    for end in ends {
        let last4: Vec<&&Reported> = quarters.iter().filter(|q| q.date <= end).rev().take(4).collect();
        let four = last4.len() == 4 && last4[0].date == end && (end - last4[3].date).num_days() <= 300;
        if four {
            out.push((end, last4.iter().map(|q| q.val).sum()));
        } else if let Some(y) = years.iter().find(|y| y.date == end) {
            out.push((end, y.val));
        }
    }
    out
}

/// Daily market values for `ticker`, from its closes (in dollars: US
/// listings), its splits (the days it split, each the new shares per old)
/// and its reported items, read in filing order.
pub fn market(ticker: Ticker, closes: &Series, splits: &Series, items: &[Reported], ten_year: &Series) -> Vec<Market> {
    let shares = as_first_reported(items, ticker, Item::SharesOutstanding);
    let equity = as_first_reported(items, ticker, Item::StockholdersEquity);
    let income = trailing_net_income(items, ticker);
    let usd_equity = |d: NaiveDate| equity.iter().find(|e| e.currency == Currency::USD && e.date == d).map(|e| e.val);
    // The cost of equity on a day: the 10-year yield then (percent, within a
    // month) plus the premium.
    let cost = |day: NaiveDate| ten_year.at(day)
        .filter(|(d, _)| (day - *d).num_days() <= 31)
        .map(|(_, y)| y / 100.0 + EQUITY_PREMIUM);
    // Each fiscal year's excess return, known from its annual report's
    // filing: net income over the book a year before, less r at year end.
    let years: Vec<(NaiveDate, NaiveDate, f64)> = first_reported(items, ticker, Item::NetIncome, Period::TwelveMonths)
        .into_iter().filter(|y| y.currency == Currency::USD)
        .filter_map(|y| {
            let before = equity.iter()
                .find(|e| e.currency == Currency::USD && (y.date - e.date).num_days().abs_diff(365) <= 10)?;
            (before.val > 0.0).then_some(())?;
            Some((y.date, known(y), y.val / before.val - cost(y.date)?))
        })
        .collect();
    let mut out = Vec::new();
    let mut cover = 0;          // index into shares of the cover in effect
    let mut split_since = 1.0;  // splits since that cover
    for &(day, close) in closes.points() {
        // A new cover page replaces the count and the splits since the last.
        let mut changed = false;
        while cover + 1 < shares.len() && known(shares[cover + 1]) <= day {
            cover += 1;
            changed = true;
        }
        if changed { split_since = 1.0; }
        let Some(s) = shares.get(cover).filter(|s| known(s) <= day) else { continue };
        let factor = splits.on(day).unwrap_or(1.0);
        if factor > 0.0 && factor != 1.0 && day > s.date {
            split_since *= factor;
        }
        let listed = s.val / shares_per_listed(ticker, s.date) * split_since;
        let market_cap = close * listed;
        let book = equity.iter().rev()
            .find(|e| e.currency == Currency::USD && e.date <= s.date && (s.date - e.date).num_days() <= 400);
        // The last four quarters reported by this cover's filing.
        let ttm = income.iter().rev().find(|(end, _)| *end <= s.date && (s.date - *end).num_days() <= 400);
        let average_book = ttm.and_then(|(end, _)| {
            let now = usd_equity(*end)?;
            let year_before = equity.iter()
                .find(|e| e.currency == Currency::USD && (*end - e.date).num_days().abs_diff(365) <= 10)
                .map(|e| e.val);
            Some(year_before.map(|b| (now + b) / 2.0).unwrap_or(now))
        });
        let known_years: Vec<(NaiveDate, f64)> = years.iter().filter(|y| y.1 <= day).map(|y| (y.0, y.2)).collect();
        out.push(Market {
            ticker,
            date: day,
            currency: Currency::USD,
            close,
            market_cap,
            book: book.map(|b| b.val),
            income: ttm.map(|(_, ni)| *ni),
            average_book,
            cost_of_equity: cost(day),
            persistence: persistence(&known_years),
        });
    }
    out
}

// The models of VALUATION.md, per unit of book value, for the apps (uniffi):
// what price-to-book a company's profitability justifies, and how long the
// market's price says its excess profitability lasts. Rates are fractions
// (ROE 0.25, r 0.09).

/// The equity premium over the 10-year Treasury yield in the cost of equity
/// (r = the yield + this): constant for now, near the long-run implied
/// premium (CAPITAL.md, "The equity premium"); to be estimated from the
/// market's own price of risk.
pub const EQUITY_PREMIUM: f64 = 0.04;

/// How much of a company's excess return survives a year: Ohlson's ω,
/// regressed through the origin on consecutive years (`years`: fiscal year
/// end, ROE − r), ω = Σ e(t)·e(t+1) / Σ e(t)², from at least three pairs of
/// years 300 to 430 days apart; clamped to [0, 0.99], where the model is
/// defined. None with fewer pairs.
pub fn persistence(years: &[(NaiveDate, f64)]) -> Option<f64> {
    let mut sorted = years.to_vec();
    sorted.sort_by_key(|y| y.0);
    let (mut num, mut den, mut pairs) = (0.0, 0.0, 0);
    for w in sorted.windows(2) {
        let gap = (w[1].0 - w[0].0).num_days();
        if !(300..=430).contains(&gap) { continue }
        num += w[0].1 * w[1].1;
        den += w[0].1 * w[0].1;
        pairs += 1;
    }
    (pairs >= 3 && den > 0.0).then(|| (num / den).clamp(0.0, 0.99))
}

/// Justified price-to-book with constant ROE and book growing at `g` < `r`
/// (VALUATION.md 2, the Gordon model in book terms): (ROE − g) / (r − g).
/// None when `g` ≥ `r`.
#[uniffi::export]
pub fn justified_price_to_book(roe: f64, r: f64, g: f64) -> Option<f64> {
    (g < r).then(|| (roe - g) / (r - g))
}

/// Price-to-book in Ohlson's model with no other information (VALUATION.md
/// 2): M/B = 1 + ω/(R − ω) · (ROE − r), R = 1 + r, abnormal earnings per unit
/// of book (last year's book taken as this year's). `omega` is how much of
/// the excess over r survives each year: 0 gone next year, near 1 lasting.
/// None when ω ≥ R.
#[uniffi::export]
pub fn ohlson_price_to_book(roe: f64, r: f64, omega: f64) -> Option<f64> {
    let big_r = 1.0 + r;
    (omega < big_r).then(|| 1.0 + omega / (big_r - omega) * (roe - r))
}

/// The persistence the price implies (VALUATION.md 8): ω = R (m − 1) /
/// ((ROE − r) + (m − 1)), m the price-to-book: the inverse of
/// `ohlson_price_to_book`. Meaningful only where ROE > r and m > 1 (a
/// company earning its keep and priced above book); None otherwise.
#[uniffi::export]
pub fn implied_persistence(price_to_book: f64, roe: f64, r: f64) -> Option<f64> {
    let (excess, premium) = (roe - r, price_to_book - 1.0);
    (excess > 0.0 && premium > 0.0).then(|| (1.0 + r) * premium / (excess + premium))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistence_is_the_decay_of_excess_returns() {
        let y = |year| NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
        // Halving each year: ω = 0.5.
        let halving = [(y(2020), 0.16), (y(2021), 0.08), (y(2022), 0.04), (y(2023), 0.02)];
        assert!((persistence(&halving).unwrap() - 0.5).abs() < 1e-12);
        // Two pairs only: too few.
        assert_eq!(persistence(&halving[..3]), None);
        // A gap of two years is no pair.
        assert_eq!(persistence(&[(y(2018), 0.1), (y(2020), 0.1), (y(2021), 0.1), (y(2022), 0.1)]), None);
        // Lasting, or growing: at most 0.99.
        assert_eq!(persistence(&[(y(2020), 0.1), (y(2021), 0.2), (y(2022), 0.4), (y(2023), 0.8)]), Some(0.99));
    }

    #[test]
    fn the_models_and_their_inverse() {
        // ROE 15%, r 9%, g 4%: (0.15 − 0.04) / (0.09 − 0.04) = 2.2.
        assert!((justified_price_to_book(0.15, 0.09, 0.04).unwrap() - 2.2).abs() < 1e-12);
        assert_eq!(justified_price_to_book(0.15, 0.09, 0.09), None);
        // ω = 0: no excess survives, so book is the price.
        assert_eq!(ohlson_price_to_book(0.15, 0.09, 0.0), Some(1.0));
        // The implied persistence gives back the price it came from.
        let m = ohlson_price_to_book(0.42, 0.09, 0.8).unwrap();
        assert!((implied_persistence(m, 0.42, 0.09).unwrap() - 0.8).abs() < 1e-12);
        // Earning less than r, or priced below book: no persistence to read.
        assert_eq!(implied_persistence(2.0, 0.05, 0.09), None);
        assert_eq!(implied_persistence(0.9, 0.15, 0.09), None);
    }

    /// The closes and the splits of (day, close, split factor) rows.
    fn prices(rows: &[(&str, f64, f64)]) -> (Series, Series) {
        let day = |s: &str| s.parse::<NaiveDate>().unwrap();
        (Series::new(rows.iter().map(|r| (day(r.0), r.1))),
         Series::new(rows.iter().filter(|r| r.2 != 1.0).map(|r| (day(r.0), r.2))))
    }

    fn fact(item: Item, date: &str, val: f64) -> Reported {
        Reported { ticker: Ticker::new("TSLA"), date: date.parse().unwrap(), p: Period::PointInTime, item, currency: Currency::USD, val, filing: None, derived: false }
    }

    #[test]
    fn split_between_covers() {
        // 1,000 shares on the July cover; a 3-for-1 split in August; the
        // October cover then states 3,000.
        let items = [
            fact(Item::StockholdersEquity, "2022-06-30", 30_000.0),
            fact(Item::SharesOutstanding, "2022-07-15", 1_000.0),
            fact(Item::SharesOutstanding, "2022-10-15", 3_000.0),
        ];
        let rows = [
            ("2022-07-14", 900.0, 1.0),   // before any cover: nothing
            ("2022-07-15", 900.0, 1.0),
            ("2022-08-25", 300.0, 3.0),   // the split
            ("2022-10-17", 330.0, 1.0),
        ];
        let m = { let (closes, splits) = prices(&rows); market(Ticker::new("TSLA"), &closes, &splits, &items, &Series::default()) };
        let caps: Vec<f64> = m.iter().map(|m| m.market_cap).collect();
        assert_eq!(caps, [900_000.0, 900_000.0, 990_000.0]);
        assert_eq!(m[0].price_to_book(), Some(30.0));
    }

    /// A cover dated December 31 but filed in April (a 20-F's) counts
    /// from April: until then the year before's cover, and its book.
    #[test]
    fn a_cover_counts_from_its_filing() {
        let filed = |date: &str, on: &str| Reported {
            filing: Some(crate::item::Filed { accession: on.into(), filed: on.parse().unwrap(), source: crate::item::Source::Edgar,
                                              form: "20-F".into(), period_end: Some(date.parse().unwrap()) }),
            ..fact(Item::SharesOutstanding, date, 0.0)
        };
        let items = [
            Reported { item: Item::StockholdersEquity, val: 10_000.0, ..filed("2023-12-31", "2024-04-18") },
            Reported { val: 100.0, ..filed("2023-12-31", "2024-04-18") },
            Reported { item: Item::StockholdersEquity, val: 20_000.0, ..filed("2024-12-31", "2025-04-17") },
            Reported { val: 100.0, ..filed("2024-12-31", "2025-04-17") },
        ];
        let rows = [("2025-02-03", 1_000.0, 1.0), ("2025-04-17", 1_000.0, 1.0)];
        let m = { let (closes, splits) = prices(&rows); market(Ticker::new("TSLA"), &closes, &splits, &items, &Series::default()) };
        let pb: Vec<Option<f64>> = m.iter().map(|m| m.price_to_book()).collect();
        // February: 2023's book; from the filing day, 2024's.
        assert_eq!(pb, [Some(10.0), Some(5.0)]);
    }
}

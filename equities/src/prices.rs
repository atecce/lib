//! Daily closes compiled into the binary (build.rs, from EQUITIES_PRICES),
//! the apps' library's included: most tickers' as traded, with their splits
//! and dividends (Tiingo's, Yahoo's: [`traded`]), some only adjusted
//! (Stooq's); without EQUITIES_PRICES, none, and callers fall back to the
//! store or the network. Adjusted closes are what returns are made of
//! ([`closes`], either kind); [`actual`] undoes an adjustment, with a
//! company's splits and dividends, where only adjusted closes are compiled.

use chrono::NaiveDate;

include!(concat!(env!("OUT_DIR"), "/prices.rs"));

/// A day compiled in, as traded: its close, and the split (its ratio, 4.0
/// for 4-for-1; 1.0 without) and dividend (per share as the shares then
/// were; 0.0 without) whose day it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traded {
    pub day: i32,
    pub close: f64,
    pub split_factor: f64,
    pub dividend: f64,
}

fn f32_at(i: usize) -> f32 { f32::from_le_bytes(BLOB[i..i + 4].try_into().unwrap()) }
fn i32_at(i: usize) -> i32 { i32::from_le_bytes(BLOB[i..i + 4].try_into().unwrap()) }

/// A ticker's compiled days, (day, close) oldest first, and its events
/// (day, split factor, dividend); whether the closes are as traded.
fn compiled(ticker: &str) -> Option<(Vec<(i32, f64)>, Vec<(i32, f64, f64)>, bool)> {
    let &(_, first, slots, at, from, count, traded) = INDEX.iter().find(|e| e.0.eq_ignore_ascii_case(ticker))?;
    let closes_start = 4 * CALENDAR_DAYS;
    let events_start = closes_start + 4 * CLOSE_SLOTS;
    let days = (0..slots as usize).filter_map(|k| {
        let close = f32_at(closes_start + 4 * (at as usize + k));
        (!close.is_nan()).then(|| (i32_at(4 * (first as usize + k)), close as f64))
    }).collect();
    let events = (from as usize..(from + count) as usize).map(|e| {
        let i = events_start + 12 * e;
        (i32_at(i), f32_at(i + 4) as f64, f32_at(i + 8) as f64)
    }).collect();
    Some((days, events, traded))
}

/// A ticker's days as traded, oldest first; None where its compiled closes
/// are only adjusted, or it has none.
pub fn traded(ticker: &str) -> Option<Vec<Traded>> {
    let (days, events, traded) = compiled(ticker)?;
    if !traded { return None }
    let mut e = events.into_iter().peekable();
    Some(days.into_iter().map(|(day, close)| {
        while e.peek().is_some_and(|ev| ev.0 < day) { e.next(); }
        let (split_factor, dividend) = match e.peek() {
            Some(&(d, s, v)) if d == day => (s, v),
            _ => (1.0, 0.0),
        };
        Traded { day, close, split_factor, dividend }
    }).collect())
}

/// A ticker's compiled closes adjusted for splits and dividends, as (day,
/// close) oldest first, the latest as traded; empty without any. Closes as
/// traded are adjusted here as Tiingo and Yahoo do: going back, each split
/// divides the closes before it by its ratio, each dividend multiplies them
/// by 1 - dividend / the close before it.
pub fn closes(ticker: &str) -> Vec<(i32, f64)> {
    let Some((days, _, traded)) = compiled(ticker) else { return Vec::new() };
    if !traded { return days }
    let rows = self::traded(ticker).unwrap_or_default();
    adjusted(&rows)
}

/// Closes as traded, adjusted (see [`closes`]).
pub fn adjusted(rows: &[Traded]) -> Vec<(i32, f64)> {
    let mut factor = 1.0;
    let mut out = vec![(0, 0.0); rows.len()];
    for i in (0..rows.len()).rev() {
        out[i] = (rows[i].day, rows[i].close * factor);
        if i > 0 {
            // The close before in this day's shares (a split the same day
            // divides it), the dividend paid on those. One at least the
            // close before is a source's error, not a distribution (two
            // among some 800 tickers: McKesson's of 1994, Johnson
            // Controls' of 2007), and is left out.
            let before = rows[i - 1].close / rows[i].split_factor;
            if rows[i].dividend > 0.0 && rows[i].dividend < before { factor *= 1.0 - rows[i].dividend / before }
            factor /= rows[i].split_factor;
        }
    }
    out
}

/// A day as the compiled closes count it: days since 1970-01-01.
pub fn day(date: NaiveDate) -> i32 {
    (date - NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()).num_days() as i32
}

/// The day a compiled close's day number is.
pub fn date(day: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap() + chrono::Duration::days(day as i64)
}

/// The actual closes behind `adjusted` (oldest first): the latest close is
/// as traded, and going back, each split (the day it takes effect, its
/// ratio: 4.0 for 4-for-1) multiplies the closes before it, and each
/// dividend (its ex-dividend day, per share as the shares then were) puts
/// back what the adjustment took out of the closes before it (an
/// adjustment by 1 - dividend / the close before).
pub fn actual(adjusted: &[(i32, f64)], splits: &[(NaiveDate, f64)], dividends: &[(NaiveDate, f64)]) -> Vec<(i32, f64)> {
    // The events, latest first: (day, split ratio or dividend).
    enum Event { Split(f64), Dividend(f64) }
    let mut events: Vec<(i32, Event)> = splits.iter().map(|&(d, r)| (day(d), Event::Split(r)))
        .chain(dividends.iter().filter(|(_, v)| *v > 0.0).map(|&(d, v)| (day(d), Event::Dividend(v))))
        .collect();
    events.sort_by(|a, b| b.0.cmp(&a.0));
    let mut events = events.into_iter().peekable();
    let mut factor = 1.0;
    let mut out: Vec<(i32, f64)> = Vec::with_capacity(adjusted.len());
    for &(d, close) in adjusted.iter().rev() {
        while let Some((_, event)) = events.next_if(|(e, _)| *e > d) {
            match event {
                Event::Split(ratio) => factor *= ratio,
                // This is the last close before the ex-dividend day: as
                // traded, the adjusted close (as the factor so far makes
                // it) plus the dividend.
                Event::Dividend(v) => if close > 0.0 { factor = (close * factor + v) / close },
            }
        }
        out.push((d, close * factor));
    }
    out.reverse();
    out
}

/// A company's dividends per share by quarter, from its filed dividends
/// per share (crate::disclosures::DividendsPerShare: a fiscal quarter's end and its period: a 10-Q's three months, a
/// 10-K's twelve, whose fourth quarter's figure isn't its own): each
/// quarter's dividend, the fourth quarter's being the third's (dividends
/// change rarely, and not in the fourth quarter so far) unless none came
/// before it (a first dividend: the year's). With each, the quarter end of
/// the filing its figure is from: a figure is per share as the shares were
/// when that was filed.
pub fn quarterly_dividends(filed: &[crate::disclosures::DividendsPerShare]) -> Vec<(NaiveDate, f64, NaiveDate)> {
    let mut by_end: std::collections::BTreeMap<NaiveDate, (Option<crate::Period>, f64)> = Default::default();
    for d in filed {
        // The first read for a quarter is kept.
        by_end.entry(d.date).or_insert((Some(d.period), d.per_share));
    }
    let mut out: Vec<(NaiveDate, f64, NaiveDate)> = Vec::new();
    for (end, (period, v)) in by_end {
        let (v, from) = match period {
            Some(crate::Period::ThreeMonths) => (v, end),
            _ => match out.last() {
                Some(&(last, q3, from)) if q3 > 0.0 && (end - last).num_days() < 120 => {
                    // The year less its three quarters, where that's a
                    // dividend held or raised (NVIDIA raised in fourth
                    // quarters); else (a year whose figures straddle a
                    // split, or a 10-K whose first figure isn't the year's)
                    // the third's.
                    let quarters: f64 = out.iter().filter(|(e, _, _)| (end - *e).num_days() < 300).map(|(_, q, _)| q).sum();
                    let fourth = v - quarters;
                    if fourth >= q3 - 1e-9 && fourth <= 1.5 * q3 { (fourth, end) } else { (q3, from) }
                }
                _ => (v, end),
            },
        };
        out.push((end, v, from));
    }
    out
}

/// The quarters after the last filed whose dividends have gone ex by
/// `through` (the last close), as the last filed: a quarter's filing comes
/// weeks after its dividend.
pub fn with_unfiled(mut quarterly: Vec<(NaiveDate, f64, NaiveDate)>, through: NaiveDate) -> Vec<(NaiveDate, f64, NaiveDate)> {
    while let Some(&(end, v, from)) = quarterly.last() {
        let next = end + chrono::Duration::days(91);
        if v <= 0.0 || next - chrono::Duration::days(45) > through { break }
        quarterly.push((next, v, from));
    }
    quarterly
}

/// The dividends of [`quarterly_dividends`] by their ex-dividend days, as
/// estimated (45 days before the fiscal quarter's end: Apple's and
/// NVIDIA's go ex 45 to 52 days before; a few days' error moves a
/// dividend's share of a close, a fraction of a percent, by those days),
/// per share as the shares were that day: a figure filed after a split
/// (its filing's quarter end and 40 days, about when it was filed) is per
/// the split's shares, so is multiplied back by the splits between.
pub fn ex_dividends(quarterly: &[(NaiveDate, f64, NaiveDate)], splits: &[(NaiveDate, f64)]) -> Vec<(NaiveDate, f64)> {
    quarterly.iter().map(|&(end, v, from)| {
        let ex = end - chrono::Duration::days(45);
        let filed = from + chrono::Duration::days(40);
        let since: f64 = splits.iter().filter(|(d, _)| ex < *d && *d <= filed).map(|(_, r)| r).product();
        (ex, v * since)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticker_without_closes_has_none() {
        assert!(closes("NOT-A-TICKER").is_empty());
    }

    fn d(y: i32, m: u32, dd: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, dd).unwrap() }

    /// Invented closes: 100 traded before a 2-for-1 split, 50 after; then
    /// a dividend of 1 when the close was 51, so the adjusted closes
    /// before it are 1 - 1/51 of the traded.
    #[test]
    fn undoes_splits_and_dividends() {
        let f = 1.0 - 1.0 / 51.0;
        let adjusted = [
            (day(d(2020, 1, 2)), 50.0 * f),   // traded 100, before the split
            (day(d(2020, 1, 3)), 51.0 * f),   // traded 51, before the dividend
            (day(d(2020, 1, 6)), 50.0),       // ex-dividend
            (day(d(2020, 1, 7)), 52.0),
        ];
        let actual = actual(&adjusted, &[(d(2020, 1, 3), 2.0)], &[(d(2020, 1, 6), 1.0)]);
        let closes: Vec<f64> = actual.iter().map(|&(_, c)| (c * 1e9).round() / 1e9).collect();
        assert_eq!(closes, [100.0, 51.0, 50.0, 52.0]);
        assert_eq!(date(adjusted[0].0), d(2020, 1, 2));
    }

    #[test]
    fn a_fourth_quarter_repeats_the_third() {
        let s = |date, period, per_share| crate::disclosures::DividendsPerShare { date, period, per_share };
        let filed = [
            s(d(2025, 6, 28), crate::Period::ThreeMonths, 0.26),
            s(d(2025, 9, 27), crate::Period::TwelveMonths, 1.04),
            s(d(2025, 12, 27), crate::Period::ThreeMonths, 0.26),
        ];
        assert_eq!(quarterly_dividends(&filed), [
            (d(2025, 6, 28), 0.26, d(2025, 6, 28)), (d(2025, 9, 27), 0.26, d(2025, 6, 28)), (d(2025, 12, 27), 0.26, d(2025, 12, 27)),
        ]);
        // A first dividend, in a fourth quarter: the year's.
        let first = [s(d(2013, 1, 27), crate::Period::TwelveMonths, 0.075)];
        assert_eq!(quarterly_dividends(&first), [(d(2013, 1, 27), 0.075, d(2013, 1, 27))]);
    }

    /// A dividend gone ex before a 7-for-1 split and filed after it, per
    /// the new shares: per the old, the day it went ex.
    #[test]
    fn a_dividend_filed_after_a_split_is_per_the_shares_then() {
        let split = [(d(2014, 6, 9), 7.0)];
        let ex = ex_dividends(&[(d(2014, 6, 28), 0.47, d(2014, 6, 28)), (d(2014, 9, 27), 0.47, d(2014, 9, 27))], &split);
        assert_eq!(ex[0].0, d(2014, 5, 14));
        assert!((ex[0].1 - 3.29).abs() < 1e-9 && ex[1].1 == 0.47);
    }

    /// Adjusting closes as traded: a 2-for-1 split halves the closes
    /// before it, a dividend of 1 on a close before of 50 (in the split
    /// shares) takes 2% off the closes before that; the latest as traded.
    #[test]
    fn closes_as_traded_adjust() {
        let row = |day, close, split_factor, dividend| Traded { day, close, split_factor, dividend };
        let rows = [row(1, 100.0, 1.0, 0.0), row(2, 52.0, 2.0, 0.0), row(3, 50.0, 1.0, 0.0), row(4, 49.0, 1.0, 1.0), row(5, 50.0, 1.0, 0.0)];
        let adj = adjusted(&rows);
        let want = [100.0 / 2.0 * 0.98, 52.0 * 0.98, 50.0 * 0.98, 49.0, 50.0];
        for ((_, a), w) in adj.iter().zip(want) { assert!((a - w).abs() < 1e-9, "{a} against {w}") }
        assert_eq!(adj.iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
    }

    /// Whatever is compiled in reads back: as traded or adjusted, each
    /// ticker's days ascending, its closes positive, its latest adjusted
    /// close its latest as traded.
    #[test]
    fn compiled_closes_read_back() {
        for t in TICKERS {
            let c = closes(t);
            assert!(!c.is_empty(), "{t}");
            assert!(c.windows(2).all(|w| w[0].0 < w[1].0) && c.iter().all(|r| r.1 > 0.0), "{t}");
            if let Some(tr) = traded(t) {
                assert_eq!(tr.len(), c.len(), "{t}");
                assert_eq!(tr.last().unwrap().close, c.last().unwrap().1, "{t}");
            }
        }
    }
}

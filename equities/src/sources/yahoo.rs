//! Yahoo Finance's chart endpoint: a listing's daily bars (close, adjusted
//! close, splits and dividends) and its latest quote, as JSON, without a
//! key. Unofficial: no published API, and Yahoo's terms restrict automated
//! use. So it is asked only for the owner's tickers of interest and
//! holdings, at personal volume, and what it returns is kept to the owner
//! (their store, their private CloudKit database), never redistributed.
//! Read into the same record as Tiingo's (store::Price), so either fills
//! the same series.
use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveDate};
use serde::Deserialize;

use super::{Header, Http};
use crate::store::{Price, Store};

/// Yahoo's symbol for a ticker: a dash for a share class ("BRK.B", "BRK-B").
pub fn symbol(ticker: &str) -> String {
    ticker.to_uppercase().replace('.', "-")
}

/// A listing's daily bars over `range` ("5d", "1y", "max"), its splits and
/// dividends with them. The whole history ("max") is asked for by dates,
/// from 1970 to an end past any day: Yahoo answers range=max with monthly
/// bars, whatever the interval asked.
pub fn chart_url(ticker: &str, range: &str) -> String {
    let span = match range {
        "max" => "period1=0&period2=9999999999".to_string(),
        r => format!("range={}", r),
    };
    format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?{}&interval=1d&events=div%2Csplits", symbol(ticker), span)
}

/// A listing's bars within the last `range` ("1d", "5d", "1mo") at
/// `interval` ("5m", "15m", "1h"): today's session as it trades, the last
/// week's. Yahoo keeps 1-minute bars for about a week, 2- to 30-minute
/// ones for 60 days, hourly for two years. Regular hours only.
pub fn intraday_url(ticker: &str, range: &str, interval: &str) -> String {
    format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range={}&interval={}&includePrePost=false", symbol(ticker), range, interval)
}

/// A listing's bars within a day or a few: each its time (seconds since
/// 1970) and close, the one trading included; and the close before the
/// range began, what the change over it is measured against.
#[derive(Clone, Debug, PartialEq)]
pub struct Intraday {
    pub bars: Vec<(i64, f64)>,
    pub previous_close: Option<f64>,
}

/// A reply's bars, as intraday_url asks for them; bars without a close
/// (a minute nothing traded) are left out.
pub fn read_intraday(ticker: &str, body: &[u8]) -> std::result::Result<Intraday, String> {
    let r = parse(ticker, body)?;
    let closes = r.indicators.quote.first().map(|q| q.close.as_slice()).unwrap_or(&[]);
    let bars = r.timestamp.iter().enumerate().filter_map(|(i, &t)| Some((t, (*closes.get(i)?)?))).collect();
    Ok(Intraday { bars, previous_close: r.meta.chart_previous_close })
}

/// A listing's latest quote, as the chart's meta gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub ticker: String,
    pub price: f64,
    /// When it traded, in seconds since 1970.
    pub time: i64,
    /// The last close before the quote's day, from the bars (Yahoo's
    /// chartPreviousClose is the close before the chart's range, not the
    /// previous session's): the price's change is against it.
    pub previous_close: Option<f64>,
    pub currency: String,
}

#[derive(Deserialize)]
struct Reply { chart: Chart }
#[derive(Deserialize)]
struct Chart { result: Option<Vec<Result>>, error: Option<YahooError> }
#[derive(Deserialize)]
struct YahooError { description: Option<String>, code: Option<String> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Result {
    meta: Meta,
    #[serde(default)]
    timestamp: Vec<i64>,
    indicators: Indicators,
    #[serde(default)]
    events: Events,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    regular_market_price: Option<f64>,
    regular_market_time: Option<i64>,
    /// The close before the chart's range began (for range=1d, the last
    /// session's).
    chart_previous_close: Option<f64>,
    #[serde(default)]
    currency: String,
    /// The exchange's offset from UTC, in seconds: a bar's day is its
    /// session's, in the exchange's time.
    #[serde(default)]
    gmtoffset: i64,
}
#[derive(Deserialize)]
struct Indicators {
    #[serde(default)]
    quote: Vec<Bars>,
    #[serde(default)]
    adjclose: Vec<AdjClose>,
}
#[derive(Deserialize)]
struct Bars { #[serde(default)] close: Vec<Option<f64>> }
#[derive(Deserialize)]
struct AdjClose { #[serde(default)] adjclose: Vec<Option<f64>> }
#[derive(Deserialize, Default)]
struct Events {
    #[serde(default)]
    dividends: std::collections::HashMap<String, Dividend>,
    #[serde(default)]
    splits: std::collections::HashMap<String, Split>,
}
#[derive(Deserialize)]
struct Dividend { amount: f64, date: i64 }
#[derive(Deserialize)]
struct Split { numerator: f64, denominator: f64, date: i64 }

fn parse(ticker: &str, body: &[u8]) -> std::result::Result<Result, String> {
    let reply: Reply = serde_json::from_slice(body).map_err(|e| format!("Yahoo's reply for {}: {}", ticker, e))?;
    if let Some(e) = reply.chart.error {
        return Err(format!("Yahoo: {} for {}", e.description.or(e.code).unwrap_or_else(|| "an error".into()), ticker));
    }
    reply.chart.result.and_then(|mut r| (!r.is_empty()).then(|| r.remove(0)))
        .ok_or_else(|| format!("Yahoo: nothing for {}", ticker))
}

/// The day of a session's timestamp, in the exchange's time.
fn day(time: i64, offset: i64) -> Option<NaiveDate> {
    DateTime::from_timestamp(time + offset, 0).map(|t| t.date_naive())
}

/// A reply's daily bars, each a store::Price given the ticker: its close,
/// its adjusted close, and on its day any split (its factor) or dividend.
/// Days without a close (a session still trading, a halt) are left out.
pub fn read_prices(ticker: &str, body: &[u8]) -> std::result::Result<Vec<Price>, String> {
    let r = parse(ticker, body)?;
    let offset = r.meta.gmtoffset;
    let closes = r.indicators.quote.first().map(|q| q.close.as_slice()).unwrap_or(&[]);
    let adjusted = r.indicators.adjclose.first().map(|a| a.adjclose.as_slice()).unwrap_or(&[]);
    let dividends: std::collections::HashMap<NaiveDate, f64> = r.events.dividends.values()
        .filter_map(|d| Some((day(d.date, offset)?, d.amount))).collect();
    let splits: std::collections::HashMap<NaiveDate, f64> = r.events.splits.values()
        .filter_map(|s| (s.denominator > 0.0).then(|| Some((day(s.date, offset)?, s.numerator / s.denominator))).flatten()).collect();
    Ok(r.timestamp.iter().enumerate().filter_map(|(i, &t)| {
        let date = day(t, offset)?;
        let close = (*closes.get(i)?)?;
        Some(Price {
            ticker: ticker.to_string(),
            date,
            close,
            adj_close: adjusted.get(i).copied().flatten(),
            split_factor: splits.get(&date).copied().unwrap_or(1.0),
            dividend: dividends.get(&date).copied().unwrap_or(0.0),
        })
    }).collect())
}

/// A reply's latest quote, and the last close before its day.
pub fn read_quote(ticker: &str, body: &[u8]) -> std::result::Result<Quote, String> {
    let r = parse(ticker, body)?;
    let time = r.meta.regular_market_time.unwrap_or(0);
    let today = day(time, r.meta.gmtoffset);
    let previous_close = read_prices(ticker, body)?.iter().rev()
        .find(|p| today.is_none_or(|t| p.date < t)).map(|p| p.close);
    Ok(Quote {
        ticker: ticker.to_string(),
        price: r.meta.regular_market_price.ok_or_else(|| format!("Yahoo: no price for {}", ticker))?,
        time,
        previous_close,
        currency: r.meta.currency,
    })
}

/// Bring a listing's prices in `store` up to date through `http`, as
/// tiingo::sync_prices does: its whole history the first time, then the
/// days since the last one kept (a range wide enough to reach it), today's
/// left out until it closes. Returns the days added.
pub fn sync_prices<S: Store>(http: Arc<dyn Http>, store: &mut S, ticker: &str, today: NaiveDate) -> std::result::Result<usize, String> {
    let last = store.prices(ticker).map_err(|e| e.to_string())?.last().map(|p| p.date);
    if last.is_some_and(|d| d >= today - Duration::days(1)) {
        return Ok(0);
    }
    let range = match last.map(|d| (today - d).num_days()) {
        None => "max",
        Some(n) if n <= 5 => "5d",
        Some(n) if n <= 28 => "1mo",
        Some(n) if n <= 360 => "1y",
        Some(_) => "max",
    };
    let headers: Vec<Header> = Vec::new();
    let reply = super::get_blocking(&*http, chart_url(ticker, range), headers).map_err(|e| e.to_string())?;
    if reply.status != 200 {
        return Err(parse(ticker, &reply.body).err().unwrap_or_else(|| format!("Yahoo: HTTP {} for {}", reply.status, ticker)));
    }
    let new: Vec<Price> = read_prices(ticker, &reply.body)?.into_iter()
        .filter(|p| last.is_none_or(|l| p.date > l) && p.date < today).collect();
    store.put_prices(&new).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An invented reply in Yahoo's layout: three sessions (New York, five
    /// hours behind UTC), the third still trading; a 2-for-1 split on the
    /// first, a dividend on the second.
    const BODY: &[u8] = br#"{"chart":{"result":[{"meta":{"currency":"USD","symbol":"ABC","regularMarketPrice":51.5,"regularMarketTime":1767370000,"chartPreviousClose":40.0,"gmtoffset":-18000},
        "timestamp":[1767191400,1767277800,1767364200],
        "events":{"splits":{"1767191400":{"date":1767191400,"numerator":2.0,"denominator":1.0,"splitRatio":"2:1"}},
                  "dividends":{"1767277800":{"amount":0.25,"date":1767277800}}},
        "indicators":{"quote":[{"close":[49.0,50.0,null]}],"adjclose":[{"adjclose":[48.5,49.75,null]}]}}],"error":null}}"#;

    #[test]
    fn reads_bars_splits_dividends_and_the_quote() {
        let p = read_prices("ABC", BODY).unwrap();
        assert_eq!(p.len(), 2, "the session still trading is left out");
        assert_eq!(p[0].date.to_string(), "2025-12-31");
        assert_eq!((p[0].close, p[0].split_factor, p[0].dividend), (49.0, 2.0, 0.0));
        assert_eq!((p[1].date.to_string().as_str(), p[1].dividend, p[1].adj_close), ("2026-01-01", 0.25, Some(49.75)));
        let q = read_quote("ABC", BODY).unwrap();
        // The quote's day is the third session's: the last close before it
        // is the second's (not chartPreviousClose).
        assert_eq!((q.price, q.previous_close, q.currency.as_str()), (51.5, Some(50.0), "USD"));
    }

    /// Intraday: every bar with a close, the one trading too, against the
    /// close before the range.
    #[test]
    fn reads_intraday_bars() {
        let i = read_intraday("ABC", BODY).unwrap();
        assert_eq!(i.bars, vec![(1767191400, 49.0), (1767277800, 50.0)]);
        assert_eq!(i.previous_close, Some(40.0));
        assert!(intraday_url("brk.b", "1d", "5m").contains("/BRK-B?range=1d&interval=5m"));
    }

    #[test]
    fn says_what_yahoo_said() {
        let body = br#"{"chart":{"result":null,"error":{"code":"Not Found","description":"No data found, symbol may be delisted"}}}"#;
        assert_eq!(read_prices("ZZZZ", body).unwrap_err(), "Yahoo: No data found, symbol may be delisted for ZZZZ");
        assert_eq!(symbol("brk.b"), "BRK-B");
        assert!(chart_url("BRK.B", "5d").contains("/BRK-B?range=5d"));
        // The whole history by dates: range=max would be monthly.
        assert!(chart_url("ABC", "max").contains("?period1=0&period2=9999999999&interval=1d"));
    }
}

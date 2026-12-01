//! Tiingo's end-of-day stock prices: each listing's daily closes, as traded,
//! with its splits and dividends. Asked for with the caller's own key (the
//! free plan: 500 symbols a month, 50 requests an hour; the data licensed
//! for personal use), in a header, never the URL, which errors quote.

use std::sync::Arc;

use chrono::NaiveDate;
use serde::Deserialize;

use super::{Header, Http};
use crate::store::{PriceRow, Store};

/// Where a listing's history starts when nothing is kept yet.
pub const HISTORY_START: NaiveDate = NaiveDate::from_ymd_opt(1962, 1, 1).unwrap();

/// Tiingo's symbol for a ticker: lower case, with a dash for a share class
/// ("BF.B" and "BRK-B" are "bf-b" and "brk-b").
pub fn symbol(ticker: &str) -> String {
    ticker.replace('.', "-").to_lowercase()
}

/// A listing's daily prices from `start` on.
pub fn prices_url(ticker: &str, start: NaiveDate) -> String {
    format!("https://api.tiingo.com/tiingo/daily/{}/prices?startDate={}", symbol(ticker), start)
}

/// The header the key goes in.
pub fn authorization(key: &str) -> Header {
    Header { name: "Authorization".into(), value: format!("Token {}", key) }
}

/// One trading day as Tiingo writes it.
#[derive(Deserialize)]
struct Day {
    /// "2021-10-01T00:00:00.000Z"
    date: String,
    close: f64,
    #[serde(rename = "adjClose")]
    adj_close: Option<f64>,
    /// Above 1 on the day a split takes effect: 3.0 for Tesla's 3-for-1.
    #[serde(rename = "splitFactor", default = "one")]
    split_factor: f64,
    #[serde(rename = "divCash", default)]
    dividend: f64,
}

fn one() -> f64 { 1.0 }

/// A reply's days as the store keeps them. Refusals come back as 200 with
/// {"detail": "..."} (a limit reached, a bad key): what Tiingo said.
pub fn read_prices(ticker: &str, body: &[u8]) -> Result<Vec<PriceRow>, String> {
    match serde_json::from_slice::<Vec<Day>>(body) {
        Ok(days) => Ok(days.into_iter().filter_map(|d| Some(PriceRow {
            ticker: ticker.to_string(),
            date: NaiveDate::parse_from_str(d.date.get(..10)?, "%Y-%m-%d").ok()?,
            close: d.close, adj_close: d.adj_close, split_factor: d.split_factor, dividend: d.dividend,
        })).collect()),
        Err(e) => Err(refusal(body).unwrap_or_else(|| format!("Tiingo's reply for {}: {}", ticker, e))),
    }
}

/// What Tiingo said when it refused: {"detail": "..."}, with a 200 (the
/// monthly symbol limit) or a 429 (the hourly request limit).
fn refusal(body: &[u8]) -> Option<String> {
    serde_json::from_slice::<serde_json::Value>(body).ok()?
        .get("detail")?.as_str().map(|d| format!("Tiingo: {}", d))
}

/// Bring a listing's prices in `store` up to date through `http`: its whole
/// history the first time, then the days since the last one kept (closes
/// are final the next day, so nothing is asked for before then). The
/// listing must be in the store (an EDGAR sync puts it there). Returns the
/// days added.
pub fn sync_prices<S: Store>(http: Arc<dyn Http>, store: &mut S, key: &str, ticker: &str, today: NaiveDate) -> Result<usize, String> {
    let last = store.prices(ticker).map_err(|e| e.to_string())?.last().map(|p| p.date);
    if last.is_some_and(|d| d >= today - chrono::Duration::days(1)) {
        return Ok(0);
    }
    let start = last.map(|d| d + chrono::Duration::days(1)).unwrap_or(HISTORY_START);
    let reply = http.get(prices_url(ticker, start), vec![authorization(key)]).map_err(|e| e.to_string())?;
    if reply.status != 200 {
        return Err(refusal(&reply.body).unwrap_or_else(|| format!("Tiingo: HTTP {} for {}", reply.status, ticker)));
    }
    let new: Vec<PriceRow> = read_prices(ticker, &reply.body)?.into_iter().filter(|p| last.is_none_or(|l| p.date > l)).collect();
    store.put_prices(&new).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_days_and_refusals() {
        let body = br#"[{"date": "2020-08-31T00:00:00.000Z", "close": 498.32, "adjClose": 166.1, "splitFactor": 5.0, "divCash": 0.0}]"#;
        let p = read_prices("TSLA", body).unwrap();
        assert_eq!((p[0].date.to_string().as_str(), p[0].split_factor), ("2020-08-31", 5.0));
        assert_eq!(read_prices("TSLA", br#"{"detail": "Error: You have run over your 500 symbol look up for this month."}"#).unwrap_err(),
                   "Tiingo: Error: You have run over your 500 symbol look up for this month.");
        assert_eq!(symbol("BRK.B"), "brk-b");
        assert!(!prices_url("BRK.B", HISTORY_START).contains("Token"));
    }
}

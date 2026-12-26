//! Tests of trading strategies on history, starting where the efficient market
//! hypothesis did (FORECASTING.md):
//!
//! - [`random_walk`]: does a price's past predict its future? Fama (1965):
//!   serial correlation of price changes, and runs of rises and falls.
//! - [`filter`]: Alexander's filter rules (1961, 1964), as Fama and Blume
//!   (1966) tested them against buying and holding.
//!
//! Prices are given (the tiingo cache's, read by the caller); returns are
//! daily log changes of the adjusted close (splits and dividends folded in), as Fama used price changes
//! with dividends added back.

use chrono::NaiveDate;

pub mod bootstrap;
pub mod deflated_sharpe;
pub mod factors;
pub mod fama_macbeth;
pub mod ipca;
pub mod newey_west;
pub mod portfolio;
pub mod filter;
pub mod random_walk;
pub mod simulate;

/// A stock's daily adjusted closes.
#[derive(Clone, Debug)]
pub struct Prices {
    pub ticker: String,
    pub dates: Vec<NaiveDate>,
    /// Adjusted for splits and dividends: comparable across the whole history.
    pub adjusted: Vec<f64>,
}

impl Prices {
    /// From (date, adjusted close) pairs in date order, between two dates
    /// (inclusive), if given; closes that aren't positive are left out.
    pub fn new(ticker: &str, closes: impl IntoIterator<Item = (NaiveDate, f64)>, from: Option<NaiveDate>, to: Option<NaiveDate>) -> Prices {
        let (mut dates, mut adjusted) = (Vec::new(), Vec::new());
        for (date, close) in closes {
            if from.is_some_and(|f| date < f) || to.is_some_and(|t| date > t) || close <= 0.0 {
                continue;
            }
            dates.push(date);
            adjusted.push(close);
        }
        Prices { ticker: ticker.to_string(), dates, adjusted }
    }

    /// Daily log changes: ln(P_t / P_{t-1}).
    pub fn log_returns(&self) -> Vec<f64> {
        self.adjusted.windows(2).map(|w| (w[1] / w[0]).ln()).collect()
    }
}

pub fn mean(x: &[f64]) -> f64 {
    if x.is_empty() { f64::NAN } else { x.iter().sum::<f64>() / x.len() as f64 }
}

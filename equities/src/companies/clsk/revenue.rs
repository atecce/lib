//! CleanSpark's revenue for fiscal 2026 (to 30 September 2026), from its
//! 10-K's instance (0001193125-26-476040, filed 24 November 2026): the
//! entity-wide us-gaap:Revenues is tagged 0 there, and the total sits in
//! its own element, clsk:DigitalCurrencyMiningRevenues, $576.534m, which
//! EDGAR's company facts don't carry (no extension elements). It agrees
//! with the income statement: operating loss $883.481m against costs and
//! expenses $1,460.015m.

use chrono::NaiveDate;
use crate::Period;

/// The years the company facts get wrong: (end, period, revenue).
pub fn rows() -> Vec<(NaiveDate, Period, f64)> {
    vec![(NaiveDate::from_ymd_opt(2026, 9, 30).unwrap(), Period::TwelveMonths, 576_534_000.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Revenue = operating loss + costs and expenses: −883.481 + 1,460.015.
    #[test]
    fn agrees_with_the_income_statement() {
        assert!((rows()[0].2 - (-883_481_000.0 + 1_460_015_000.0)).abs() < 1.0);
    }
}

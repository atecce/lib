//! Interest a megawatt-hour, for the companies that state their power, by
//! the same day rule as revenue per megawatt (power.rs): the interest
//! expense of the twelve months to the power's own day over that year's
//! megawatt-hours (a year's average draw, or active capacity, × 8,760);
//! and its share of revenue over the same year (drawn where stated, else
//! capacity): interest coverage in physical terms, the megawatt-hours
//! cancelling, but taken only where power is known, so a sort on it is
//! among the physical companies alone. A company with no interest expense
//! filed has none (not zero: unstated isn't nothing). Long the lightly
//! indebted: the hypothesis Hayek's reading of a long, borrowed structure
//! gives; untested.
//!
//! Scored as a forecast, under equities::forecasts' rules, it would be
//! registered before any outcome with its spec fixed: the sign of its
//! coefficient on next year's excess return on equity (Ohlson's abnormal
//! earnings, beyond ω times this year's) across the companies with power
//! known at each 10-K, one observation per fiscal year, only outcomes after
//! the registration, at least twenty before it's judged, |t| > 3 the bar.
//! Not registered: that's the user's call.

use chrono::NaiveDate;

use super::{Context, Def};
use crate::listing::Report;

const HOURS: f64 = 8_760.0;

pub const DEFS: &[Def] = &[
    Def { key: "interest_per_mwh_capacity", low_minus_high: true, usd_only: true, compute: |c: &Context| per_mwh(c, c.power.capacity) },
    Def { key: "interest_per_mwh_drawn", low_minus_high: true, usd_only: true, compute: |c: &Context| per_mwh(c, c.power.drawn) },
    Def {
        key: "interest_share_of_revenue",
        low_minus_high: true,
        usd_only: false,
        compute: |c: &Context| {
            let (day, _) = c.power.drawn.or(c.power.capacity)?;
            Some((c.interest_for)(day)? / (c.revenue_for)(day).filter(|r| *r > 0.0)?)
        },
    },
];

fn per_mwh(c: &Context, reading: Option<(NaiveDate, f64)>) -> Option<f64> {
    let (day, mw) = reading?;
    Some((c.interest_for)(day)? / (Some(mw).filter(|m| *m > 0.0)? * HOURS))
}

/// The interest expense of the twelve months ending about `end`, as known
/// by `date`: a report's InterestExpense filed by then, else lib's own
/// reading (companies::interest_expense: the statements', or a company's
/// note) for a fiscal year that ended at least 75 days before `date`, a
/// 10-K's usual lag, its filing day not kept.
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

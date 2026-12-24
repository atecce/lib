//! Revenue per megawatt, for the companies that state their power
//! (crate::energy): the last year's revenue over its active capacity (a
//! neocloud's, a miner's) or over its average draw (a year's MWh over its
//! hours, as a sustainability report states them: the hyperscalers'). The
//! revenue is the twelve months to the power's own day, so a year's draw
//! is set against that year's revenue, not a later one's (a fast grower's
//! latest revenue over an older year's power would flatter it). Few
//! companies yet, so its distribution is over them alone; dollars only.

use chrono::NaiveDate;

use super::{Context, Def};
use crate::listing::Report;

/// How long after a power reading's period it's public: a results
/// release's capacity some six weeks after its quarter, a sustainability
/// report's year of draw some six months after it (they don't record when
/// they were published, so a reading counts as known only this long after).
const CAPACITY_KNOWN_AFTER_DAYS: i64 = 45;
const DRAW_KNOWN_AFTER_DAYS: i64 = 180;

pub const DEFS: &[Def] = &[
    Def { key: "revenue_per_mw_capacity", low_minus_high: false, usd_only: true, compute: |c: &Context| per_mw(c, c.power.capacity) },
    Def { key: "revenue_per_mw_drawn", low_minus_high: false, usd_only: true, compute: |c: &Context| per_mw(c, c.power.drawn) },
];

fn per_mw(c: &Context, reading: Option<(NaiveDate, f64)>) -> Option<f64> {
    let (day, mw) = reading?;
    Some((c.revenue_for)(day)? / Some(mw).filter(|m| *m > 0.0)?)
}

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

/// The revenue of the twelve months ending about `end` (within six weeks:
/// fiscal years end where they end), as first reported in a filing made by
/// `date`.
pub fn revenue_for_year_ending(reports: &[Report], end: NaiveDate, date: NaiveDate) -> Option<f64> {
    reports.iter()
        .filter(|r| r.item == "Revenue" && r.period == "12m" && r.filed_at <= date && (r.period_end - end).num_days().abs() <= 45)
        .min_by_key(|r| ((r.period_end - end).num_days().abs(), r.filed_at))
        .map(|r| r.value)
}

//! What the app's charts compute from the series the API serves: inflation
//! over a year, the output gap, the Taylor rule, price to rent, the mortgage
//! payment, shares of GDP. Exported to the apps (uniffi), so the phone and
//! the server compute them with the same code.
//!
//! A series is `Observation`s: a time, in seconds since 1970 (UTC; the API
//! dates a point at midnight UTC), and a value. "As of" a time means the last
//! value on or before it, within 400 days.

use chrono::{DateTime, Months};

/// One point of a series: `time` in seconds since 1970 UTC.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Observation {
    pub time: f64,
    pub value: f64,
}

const STALE_AFTER: f64 = 400.0 * 86_400.0;

/// The value of `points` (oldest first) as of `time`: the last on or before
/// it, if within 400 days.
fn value_at(points: &[Observation], time: f64) -> Option<f64> {
    let i = points.partition_point(|p| p.time <= time);
    let p = points.get(i.checked_sub(1)?)?;
    (time - p.time < STALE_AFTER).then_some(p.value)
}

/// The same calendar time a year before (UTC; February 29 to February 28).
fn year_before(time: f64) -> Option<f64> {
    let t = DateTime::from_timestamp(time.floor() as i64, 0)?;
    Some(t.checked_sub_months(Months::new(12))?.timestamp() as f64 + time.fract())
}

/// Percent change over twelve months, for an index (CPI, PCE): each point
/// against the one exactly a year before it, where there is one.
#[uniffi::export]
pub fn year_over_year(points: Vec<Observation>) -> Vec<Observation> {
    let by_time: std::collections::HashMap<u64, f64> = points.iter().rev().map(|p| (p.time.to_bits(), p.value)).collect();
    points.iter().filter_map(|p| {
        let before = *by_time.get(&year_before(p.time)?.to_bits())?;
        (before != 0.0).then(|| Observation { time: p.time, value: 100.0 * (p.value / before - 1.0) })
    }).collect()
}

/// `actual` against `potential`, in percent of potential, where both have
/// the time: the output gap, from real GDP and CBO's potential.
#[uniffi::export]
pub fn percent_gap(actual: Vec<Observation>, potential: Vec<Observation>) -> Vec<Observation> {
    let by_time: std::collections::HashMap<u64, f64> = potential.iter().rev().map(|p| (p.time.to_bits(), p.value)).collect();
    actual.iter().filter_map(|p| {
        let pot = *by_time.get(&p.time.to_bits())?;
        (pot != 0.0).then(|| Observation { time: p.time, value: 100.0 * (p.value / pot - 1.0) })
    }).collect()
}

/// `a - b` at `a`'s times, `b` as of each: unemployment against its natural
/// rate, the 30-year mortgage over the 10-year Treasury.
#[uniffi::export]
pub fn difference(a: Vec<Observation>, b: Vec<Observation>) -> Vec<Observation> {
    a.iter().filter_map(|p| value_at(&b, p.time).map(|v| Observation { time: p.time, value: p.value - v })).collect()
}

/// Taylor's rule (1993): i = r* + π + ½(π − π*) + ½·gap, at the inflation
/// series' times, the gap and r* as of each (r* constant, Taylor's 2, or the
/// New York Fed's estimates over time); `target` is π*.
#[uniffi::export]
pub fn taylor_rule(inflation: Vec<Observation>, gap: Vec<Observation>, r_star: Vec<Observation>, target: f64) -> Vec<Observation> {
    inflation.iter().filter_map(|p| {
        let (g, r) = (value_at(&gap, p.time)?, value_at(&r_star, p.time)?);
        Some(Observation { time: p.time, value: r + p.value + 0.5 * (p.value - target) + 0.5 * g })
    }).collect()
}

/// `a / b` at `a`'s times (`b` as of each), scaled to 100 at the first:
/// price to rent, from a house price index and a rent index.
#[uniffi::export]
pub fn ratio_index(a: Vec<Observation>, b: Vec<Observation>) -> Vec<Observation> {
    let ratios: Vec<Observation> = a.iter().filter_map(|p| {
        value_at(&b, p.time).filter(|v| *v != 0.0).map(|v| Observation { time: p.time, value: p.value / v })
    }).collect();
    match ratios.first().map(|r| r.value) {
        Some(first) if first != 0.0 => ratios.iter().map(|r| Observation { time: r.time, value: 100.0 * r.value / first }).collect(),
        _ => Vec::new(),
    }
}

/// The monthly payment on a fixed-rate loan: `principal` at `annual_rate`
/// percent, over `months`.
#[uniffi::export]
pub fn monthly_payment(principal: f64, annual_rate: f64, months: u32) -> f64 {
    let i = annual_rate / 100.0 / 12.0;
    if i <= 0.0 { return principal / months as f64 }
    principal * i / (1.0 - (1.0 + i).powf(-(months as f64)))
}

/// The monthly payment on the median house sold (`prices`), borrowing all
/// but `down` of it for 30 years at the mortgage rate as of each (`rates`).
#[uniffi::export]
pub fn median_payment(prices: Vec<Observation>, rates: Vec<Observation>, down: f64) -> Vec<Observation> {
    prices.iter().filter_map(|p| {
        value_at(&rates, p.time).map(|r| Observation { time: p.time, value: monthly_payment(p.value * (1.0 - down), r, 360) })
    }).collect()
}

/// `a` as a percent of `b` (as of each of `a`'s times), `scale` first
/// putting `a` in `b`'s units (millions over billions: 1e-3).
#[uniffi::export]
pub fn percent_of(a: Vec<Observation>, b: Vec<Observation>, scale: f64) -> Vec<Observation> {
    a.iter().filter_map(|p| {
        value_at(&b, p.time).filter(|v| *v > 0.0).map(|v| Observation { time: p.time, value: p.value * scale / v * 100.0 })
    }).collect()
}

/// Each value times `by` (millions to trillions: 1e-6).
#[uniffi::export]
pub fn scaled(points: Vec<Observation>, by: f64) -> Vec<Observation> {
    points.iter().map(|p| Observation { time: p.time, value: p.value * by }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: f64 = 86_400.0;
    fn at(days: f64, value: f64) -> Observation { Observation { time: days * DAY, value } }

    #[test]
    fn a_year_over_year_and_its_leap_day() {
        // 2024-02-29 looks back to 2023-02-28, as Swift's calendar does.
        let leap = 19_782.0;
        let out = year_over_year(vec![at(leap - 366.0, 100.0), at(leap, 103.0)]);
        assert_eq!(out.len(), 1);
        assert!((out[0].value - 3.0).abs() < 1e-9);
    }

    #[test]
    fn as_of_reads_the_last_value_within_400_days() {
        let b = vec![at(0.0, 1.0), at(10.0, 2.0)];
        assert_eq!(difference(vec![at(5.0, 10.0), at(10.0, 10.0), at(500.0, 10.0)], b),
                   vec![at(5.0, 9.0), at(10.0, 8.0)]);
    }

    #[test]
    fn taylor_and_payments() {
        // π 3, gap 1, r* 2, target 2: 2 + 3 + 0.5 + 0.5 = 6.
        assert_eq!(taylor_rule(vec![at(1.0, 3.0)], vec![at(0.0, 1.0)], vec![at(0.0, 2.0)], 2.0), vec![at(1.0, 6.0)]);
        // $100,000 at 6% for 30 years: $599.55 a month.
        assert!((monthly_payment(100_000.0, 6.0, 360) - 599.55).abs() < 0.01);
        assert_eq!(monthly_payment(360.0, 0.0, 360), 1.0);
        let idx = ratio_index(vec![at(0.0, 2.0), at(1.0, 3.0)], vec![at(0.0, 1.0)]);
        assert_eq!(idx, vec![at(0.0, 100.0), at(1.0, 150.0)]);
        assert_eq!(percent_of(vec![at(0.0, 5_000_000.0)], vec![at(0.0, 20_000.0)], 1e-3), vec![at(0.0, 25.0)]);
    }
}

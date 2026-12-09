//! Series lined up for learning on the device: a target and its features,
//! each a series of dated observations, put on calendar quarters (a point's
//! quarter is its date's), the features `lag` quarters before the target.
//! A regressor fitted to the rows (Create ML, on the phone) predicts the
//! target from what was known `lag` quarters earlier; the features of the
//! latest quarter give the prediction for the quarter to come.

use chrono::{DateTime, Datelike};

use crate::measures::Observation;

/// One quarter's target and the features `lag` quarters before it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LaggedRow {
    /// The target's quarter: year × 4 + (quarter − 1).
    pub quarter: i32,
    /// NaN for the quarter to come.
    pub target: f64,
    pub features: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Lagged {
    /// Oldest first: every quarter with the target and all the features.
    pub rows: Vec<LaggedRow>,
    /// The quarter after the latest with all the features, to predict:
    /// None when its target is already known, or a feature is missing.
    pub next: Option<LaggedRow>,
}

fn quarter(time: f64) -> Option<i32> {
    let d = DateTime::from_timestamp(time as i64, 0)?.date_naive();
    Some(d.year() * 4 + (d.month0() / 3) as i32)
}

/// Each quarter's last observation.
fn by_quarter(series: &[Observation]) -> std::collections::BTreeMap<i32, f64> {
    let mut m = std::collections::BTreeMap::new();
    for o in series {
        if let Some(q) = quarter(o.time) { if o.value.is_finite() { m.insert(q, o.value); } }
    }
    m
}

/// The target and features lined up, the features `lag` quarters earlier.
#[uniffi::export]
pub fn lagged(target: Vec<Observation>, features: Vec<Vec<Observation>>, lag: u32) -> Lagged {
    let target = by_quarter(&target);
    let features: Vec<_> = features.iter().map(|f| by_quarter(f)).collect();
    let at = |q: i32| -> Option<Vec<f64>> { features.iter().map(|f| f.get(&q).copied()).collect() };
    let lag = lag as i32;
    let rows = target.iter().filter_map(|(q, y)| Some(LaggedRow { quarter: *q, target: *y, features: at(q - lag)? })).collect();
    // The latest quarter every feature has, and the target it points to.
    let latest = features.iter().map(|f| f.keys().copied().collect::<std::collections::BTreeSet<i32>>())
        .reduce(|a, b| a.intersection(&b).copied().collect()).and_then(|s| s.into_iter().max());
    let next = latest.filter(|q| !target.contains_key(&(q + lag)))
        .and_then(|q| Some(LaggedRow { quarter: q + lag, target: f64::NAN, features: at(q)? }));
    Lagged { rows, next }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, m: u32, v: f64) -> Observation {
        let t = chrono::NaiveDate::from_ymd_opt(y, m, 28).unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp() as f64;
        Observation { time: t, value: v }
    }

    #[test]
    fn lines_up_a_quarter_back() {
        // Bookings each quarter of 2025 and Q1 2026; users through Q2 2026.
        let bookings = vec![at(2025, 3, 270.0), at(2025, 6, 268.0), at(2025, 9, 282.0), at(2025, 12, 337.0), at(2026, 3, 308.0)];
        let users = vec![at(2025, 3, 46.6), at(2025, 6, 47.7), at(2025, 9, 50.5), at(2025, 12, 52.7), at(2026, 3, 56.5), at(2026, 6, 58.7)];
        let l = lagged(bookings, vec![users], 1);
        // Q2 2025's bookings against Q1's users, … Q1 2026's against Q4's.
        assert_eq!(l.rows.len(), 4);
        assert_eq!((l.rows[0].target, l.rows[0].features[0]), (268.0, 46.6));
        // Q2 2026's users give Q3 2026's bookings to predict.
        let next = l.next.unwrap();
        assert_eq!((next.quarter, next.features[0]), (2026 * 4 + 2, 58.7));
        assert!(next.target.is_nan());
    }
}

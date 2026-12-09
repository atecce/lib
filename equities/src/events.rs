//! Events and what prices did around them: a dated list of events of one
//! kind (the Israel–Iran war's escalations), and an asset's move from the
//! close before an event to some days after, against its own ordinary
//! volatility. Tanker freight (BWET) against oil (BNO): which priced the
//! threat to the Strait of Hormuz, and how fast it gave it back.

/// An event: its day and what happened.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Event {
    /// "2025-06-13"
    pub date: String,
    pub what: String,
}

/// The Israel–Iran war's escalations, as known to mid-2025.
#[uniffi::export]
pub fn israel_iran() -> Vec<Event> {
    [
        ("2024-04-01", "Israel strikes Iran's consulate in Damascus"),
        ("2024-04-13", "Iran's drones and missiles on Israel"),
        ("2024-04-19", "Israel strikes Isfahan"),
        ("2024-10-01", "Iran's ballistic missiles on Israel"),
        ("2024-10-26", "Israel strikes Iran, sparing its oil"),
        ("2025-06-13", "Israel's strikes begin the twelve-day war"),
        ("2025-06-22", "US strikes Fordow, Natanz and Isfahan"),
        ("2025-06-24", "The ceasefire"),
    ].into_iter().map(|(d, w)| Event { date: d.into(), what: w.into() }).collect()
}

/// An asset's move around an event.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Move {
    /// From the last close before the event to `after` closes later, as a
    /// fraction (0.36: up 36%).
    pub change: f64,
    /// The change over the standard deviation of such moves in the year
    /// before (daily returns' over 250 days, times √(after)).
    pub sigmas: f64,
}

/// The move of a series of daily closes (dates as "YYYY-MM-DD", in order)
/// around `date`: None without a close before it, `after` closes after it,
/// or a year of history before.
#[uniffi::export]
pub fn move_around(dates: Vec<String>, closes: Vec<f64>, date: String, after: u32) -> Option<Move> {
    let before = dates.iter().rposition(|d| *d < date)?;
    let end = before + after as usize;
    if end >= closes.len() || before < 250 || closes[before] <= 0.0 {
        return None;
    }
    let change = closes[end] / closes[before] - 1.0;
    let returns: Vec<f64> = (before - 249..=before).map(|i| closes[i] / closes[i - 1] - 1.0).collect();
    let mean = returns.iter().sum::<f64>() / returns.len() as f64;
    let sd = (returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (returns.len() - 1) as f64).sqrt();
    Some(Move { change, sigmas: if sd > 0.0 { change / (sd * (after as f64).sqrt()) } else { 0.0 } })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_after_a_quiet_year() {
        // A year alternating ±1%, then up 36% over six days.
        let mut dates = Vec::new();
        let mut closes = Vec::new();
        let mut p = 100.0;
        for i in 0..300 {
            dates.push(format!("2024-{:02}-{:02}", 1 + i / 28, 1 + i % 28));
            if i < 260 { p *= if i % 2 == 0 { 1.01 } else { 0.99 } } else if i < 266 { p *= 1.36f64.powf(1.0 / 6.0) }
            closes.push(p);
        }
        let event = dates[260].clone();
        let m = move_around(dates, closes, event, 6).unwrap();
        assert!((m.change - 0.36).abs() < 0.01, "{}", m.change);
        assert!(m.sigmas > 10.0, "{}", m.sigmas);
        assert_eq!(israel_iran().len(), 8);
    }
}

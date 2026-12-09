//! What the owner looks at, as rows to learn from: the device's visits to
//! companies' screens (each a time) and its marks, turned into one row per
//! company and day, its features what the history said that day and its
//! label whether the company was opened in the days after. A classifier
//! fitted to the rows on the device (Create ML) ranks companies by how
//! likely they are to be opened next, so alerts and lists can follow what
//! the owner actually attends to. Nothing here leaves the device.

/// One visit to a company's screen: seconds since 1970.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Visit {
    pub ticker: String,
    pub at: i64,
}

/// A company on a day: what its history said then, and (for training)
/// whether it was opened within the horizon after.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AttentionRow {
    pub ticker: String,
    /// Days since 1970.
    pub day: i32,
    pub visits_7: u32,
    pub visits_30: u32,
    pub visits_90: u32,
    /// Days since the last visit before the day, 365 at most (never).
    pub days_since: u32,
    /// Marked to keep.
    pub marked: bool,
    /// Opened within the horizon after the day; false for today's rows.
    pub opened: bool,
}

const DAY: i64 = 86_400;

fn row(ticker: &str, times: &[i64], day: i32, marked: bool, horizon: i32) -> AttentionRow {
    let start = day as i64 * DAY;
    let before = |days: i64| times.iter().filter(|t| **t < start && **t >= start - days * DAY).count() as u32;
    let last = times.iter().filter(|t| **t < start).max();
    let days_since = last.map(|t| ((start - t) / DAY).min(365) as u32).unwrap_or(365);
    let opened = times.iter().any(|t| *t >= start && *t < start + horizon as i64 * DAY);
    AttentionRow { ticker: ticker.to_string(), day, visits_7: before(7), visits_30: before(30), visits_90: before(90), days_since, marked, opened }
}

/// The training rows: for every company visited, every day from its first
/// visit to `horizon` days before `today` (so each label is known), one
/// row. `marked` names the companies marked to keep.
#[uniffi::export]
pub fn attention_samples(visits: Vec<Visit>, marked: Vec<String>, today: i32, horizon: i32) -> Vec<AttentionRow> {
    let mut by: std::collections::BTreeMap<String, Vec<i64>> = std::collections::BTreeMap::new();
    for v in visits { by.entry(v.ticker.to_uppercase()).or_default().push(v.at) }
    let mut rows = Vec::new();
    for (ticker, times) in &by {
        let Some(first) = times.iter().min() else { continue };
        let is_marked = marked.iter().any(|m| m.eq_ignore_ascii_case(ticker));
        for day in (first / DAY) as i32 + 1..=today - horizon {
            rows.push(row(ticker, times, day, is_marked, horizon));
        }
    }
    rows
}

/// Today's rows, to score: one for each company visited or marked.
#[uniffi::export]
pub fn attention_today(visits: Vec<Visit>, marked: Vec<String>, today: i32) -> Vec<AttentionRow> {
    let mut by: std::collections::BTreeMap<String, Vec<i64>> = std::collections::BTreeMap::new();
    for v in visits { by.entry(v.ticker.to_uppercase()).or_default().push(v.at) }
    for m in &marked { by.entry(m.to_uppercase()).or_default(); }
    by.iter().map(|(t, times)| row(t, times, today, marked.iter().any(|m| m.eq_ignore_ascii_case(t)), 0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_from_visits() {
        let v = |t: &str, day: i64| Visit { ticker: t.into(), at: day * DAY + 3_600 };
        // NVDA every other day from day 100 to 120; AAPL once, on day 105.
        let mut visits: Vec<Visit> = (100..=120).step_by(2).map(|d| v("NVDA", d)).collect();
        visits.push(v("aapl", 105));
        let rows = attention_samples(visits.clone(), vec!["NVDA".into()], 130, 7);
        // Days 101..=123 for NVDA, 106..=123 for AAPL.
        assert_eq!(rows.iter().filter(|r| r.ticker == "NVDA").count(), 23);
        assert_eq!(rows.iter().filter(|r| r.ticker == "AAPL").count(), 18);
        let d110 = rows.iter().find(|r| r.ticker == "NVDA" && r.day == 110).unwrap();
        // Before day 110: visits on 104, 106, 108 in the last 7 days.
        assert_eq!((d110.visits_7, d110.days_since, d110.marked, d110.opened), (3, 1, true, true));
        let a = rows.iter().find(|r| r.ticker == "AAPL" && r.day == 120).unwrap();
        assert_eq!((a.visits_30, a.days_since, a.opened), (1, 14, false));
        let today = attention_today(visits, vec!["TSLA".into()], 130);
        assert_eq!(today.len(), 3);
        let t = today.iter().find(|r| r.ticker == "TSLA").unwrap();
        assert_eq!((t.days_since, t.marked), (365, true));
    }
}

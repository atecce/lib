//! Operating metrics companies report in prose, not statements: the
//! numbers a company chooses to put in its shareholder letters and earnings
//! releases (an 8-K's EX-99), which no accounting standard defines and no
//! XBRL tag carries. Each is read by a pattern of its own, with the
//! sentence kept as evidence, like `labor`'s.
//!
//! - Airbnb's long-term stays: the share of gross nights booked from stays
//!   of 28 nights or more, in each quarter's letter (2021–Q1 2024; after
//!   that the letters describe the trend without the share).
//! - Duolingo's users, subscribers and bookings: the summary table of each
//!   shareholder letter (from Q3 2023; each with the year before's column),
//!   and its monthly active users, in a footnote.
//!
//! Rents by market are `crate::rent`; headcount and pay, `crate::labor`.

use regex::Regex;
use std::sync::LazyLock;

/// A metric found: its name, its period as written ("Q1 2024"), its value
/// and the sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Metric {
    pub name: &'static str,
    pub period: String,
    pub value: f64,
    pub sentence: String,
}

/// The metrics in one document's text.
pub fn read(text: &str) -> Vec<Metric> {
    let mut out = Vec::new();
    out.extend(long_term_stays(text));
    out.extend(duolingo(text));
    out
}

/// Airbnb: "In Q1 2024, long-term stays of 28 days or more accounted for
/// 17% of gross nights booked": the first share in the sentence is the
/// quarter's (a comparison to an earlier one follows it).
fn long_term_stays(text: &str) -> Option<Metric> {
    static SENTENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)[^.]*long-term stays of 28 (?:days|nights) or more[^.]*?(\d{1,2})% of (?:gross )?nights booked[^.]*\."
    ).unwrap());
    static PERIOD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(Q[1-4])(?:\s+(20\d\d))?\b").unwrap());
    static COMPARED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:from|compared (?:to|with)|than|versus|vs\.?|relative to|over)\s*$").unwrap());
    let c = SENTENCE.captures(text)?;
    let sentence = c.get(0).unwrap().as_str().trim().to_string();
    let value: f64 = c.get(1)?.as_str().parse().ok()?;
    // The quarter the share is for, not one it's compared with ("up 16%
    // from Q4 2019"); a bare "Q4" when the letter leaves the year out,
    // for the caller to date by the filing.
    let period = PERIOD.captures_iter(&sentence)
        .find(|p| !COMPARED.is_match(&sentence[..p.get(0).unwrap().start()]))
        .map(|p| match p.get(2) { Some(y) => format!("{} {}", &p[1], y.as_str()), None => p[1].to_string() })
        .unwrap_or_default();
    Some(Metric { name: "long_term_stay_share", period, value, sentence })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airbnbs_long_term_stays() {
        let m = read("Trip Length In Q1 2024, long-term stays of 28 days or more accounted for 17% of gross nights booked, compared to 18% in Q1 2023. Next.");
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].name, m[0].period.as_str(), m[0].value), ("long_term_stay_share", "Q1 2024", 17.0));
        let m = read("During Q3 2023, long-term stays of 28 days or more remained steadfast, accounting for 18% of gross nights booked.");
        assert_eq!((m[0].period.as_str(), m[0].value), ("Q3 2023", 18.0));
        assert!(read("Growth in short-term stays continued to outpace long-term stays (trips of 28 days or more).").is_empty());
        // The quarter's own, not the one compared with; the year left out.
        let m = read("Long-term stays of 28 nights or more accounted for 22% of gross nights booked in Q4, up 16% from Q4 2019.");
        assert_eq!((m[0].period.as_str(), m[0].value), ("Q4", 22.0));
    }
}

/// The period an earnings release is for, from its own title ("2nd Quarter
/// 2026 Earnings Release", "SECOND QUARTER 2026" → "Q2 2026").
pub fn release_period(text: &str) -> Option<String> {
    static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:([1-4])(?:st|nd|rd|th)|(first|second|third|fourth)) Quarter (20\d\d)\b"
    ).unwrap());
    static COLUMN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bQ([1-4]) (20\d\d)\b").unwrap());
    // No title: a supplement's columns are headed by the quarter ("Q3 2026").
    let Some(c) = TITLE.captures(text) else {
        static SHORT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b([1-4])Q(\d\d)\b").unwrap());
        return COLUMN.captures(text).map(|c| format!("Q{} {}", &c[1], &c[2]))
            .or_else(|| SHORT.captures(text).map(|c| format!("Q{} 20{}", &c[1], &c[2])));
    };
    let q = match c.get(1) {
        Some(n) => n.as_str().to_string(),
        None => match c[2].to_lowercase().as_str() { "first" => "1", "second" => "2", "third" => "3", _ => "4" }.to_string(),
    };
    Some(format!("Q{} {}", q, &c[3]))
}

#[cfg(test)]
mod period_tests {
    #[test]
    fn a_release_dates_itself() {
        assert_eq!(super::release_period("2nd Quarter 2026 Earnings Release").as_deref(), Some("Q2 2026"));
        assert_eq!(super::release_period("AVALONBAY SECOND QUARTER 2026 RESULTS").as_deref(), Some("Q2 2026"));
        assert_eq!(super::release_period("Units Q3 2026 Q3 2025 % Chg").as_deref(), Some("Q3 2026"));
        assert_eq!(super::release_period("Contribution 3Q26 3Q25 Growth").as_deref(), Some("Q3 2026"));
    }
}

/// Duolingo's shareholder letters: "Summary of Financial and Key Operating
/// Metrics (in millions) Q3 2025 Q3 2026 YoY User Metrics Daily active users
/// (DAUs) (1) 50.5 64.9 29% Paid subscribers (period end) 11.5 13.1 …", both
/// quarters' values, in millions; and "MAUs were 135.3 million and 153.1
/// million for the three months ended …" in a footnote.
fn duolingo(text: &str) -> Vec<Metric> {
    static HEADER: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"Summary of Financial and Key Operating Metrics \(in millions\) (Q[1-4] 20\d\d) (Q[1-4] 20\d\d)"
    ).unwrap());
    static MAUS: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"MAUs were ([\d.]+) million and ([\d.]+) million for the three months ended [^.]*"
    ).unwrap());
    let Some(h) = HEADER.captures(text) else { return vec![] };
    let (before, now) = (h[1].to_string(), h[2].to_string());
    let table = &text[h.get(0).unwrap().end()..];
    let table = &table[..table.len().min(1500)];
    let mut out = Vec::new();
    for (name, label) in [
        ("daily_active_users", r"Daily active users \(DAUs\)(?: \(\d\))?"),
        ("paid_subscribers", r"Paid subscribers \(period end\)(?: \(\d\))?"),
        ("subscription_bookings", r"Subscription bookings(?: \(\d\))?"),
        ("total_bookings", r"Total bookings(?: \(\d\))?"),
    ] {
        let Ok(re) = Regex::new(&format!(r"{} \$?([\d,.]+) \$?([\d,.]+)", label)) else { continue };
        let Some(c) = re.captures(table) else { continue };
        let sentence = c.get(0).unwrap().as_str().to_string();
        for (period, i) in [(&before, 1), (&now, 2)] {
            if let Ok(v) = c[i].replace(',', "").parse::<f64>() {
                out.push(Metric { name, period: period.clone(), value: v, sentence: sentence.clone() });
            }
        }
    }
    if let Some(c) = MAUS.captures(text) {
        let sentence = c.get(0).unwrap().as_str().to_string();
        for (period, i) in [(&before, 1), (&now, 2)] {
            if let Ok(v) = c[i].parse::<f64>() {
                out.push(Metric { name: "monthly_active_users", period: period.clone(), value: v, sentence: sentence.clone() });
            }
        }
    }
    out
}

#[cfg(test)]
mod duolingo_tests {
    use super::*;

    #[test]
    fn a_shareholder_letters_table() {
        let m = read("Outlook Summary of Financial and Key Operating Metrics (in millions) Q3 2025 Q3 2026 YoY User Metrics Daily active users (DAUs) (1) 50.5 64.9 29% Paid subscribers (period end) 11.5 13.1 14% Operating Metrics Subscription bookings $240.3 $278.4 16% Total bookings $281.9 $316.1 12% GAAP Financial Measures Revenues $271.7 $309.0 14% (1) We primarily evaluate user engagement using DAUs. MAUs were 135.3 million and 153.1 million for the three months ended September 30, 2025 and 2026, respectively.");
        let get = |n: &str, p: &str| m.iter().find(|x| x.name == n && x.period == p).map(|x| x.value);
        assert_eq!(get("daily_active_users", "Q3 2026"), Some(64.9));
        assert_eq!(get("daily_active_users", "Q3 2025"), Some(50.5));
        assert_eq!(get("paid_subscribers", "Q3 2026"), Some(13.1));
        assert_eq!(get("total_bookings", "Q3 2025"), Some(281.9));
        assert_eq!(get("subscription_bookings", "Q3 2026"), Some(278.4));
        assert_eq!(get("monthly_active_users", "Q3 2026"), Some(153.1));
        assert_eq!(m.len(), 10);
    }
}

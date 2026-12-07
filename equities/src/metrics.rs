//! Operating metrics companies report in prose, not statements: the
//! numbers a company chooses to put in its shareholder letters and earnings
//! releases (an 8-K's EX-99), which no accounting standard defines and no
//! XBRL tag carries. Each is read by a pattern of its own, with the
//! sentence kept as evidence, like `labor`'s.
//!
//! - Airbnb's long-term stays: the share of gross nights booked from stays
//!   of 28 nights or more, in each quarter's letter (2021–Q1 2024; after
//!   that the letters describe the trend without the share).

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

/// A measure for one market, from a company's table by market.
#[derive(Clone, Debug, PartialEq)]
pub struct MarketMetric {
    pub market: String,
    pub name: &'static str,
    pub value: f64,
}

/// The period an earnings release is for, from its own title ("2nd Quarter
/// 2026 Earnings Release" → "Q2 2026").
pub fn release_period(text: &str) -> Option<String> {
    static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b([1-4])(?:st|nd|rd|th) Quarter (20\d\d)\b").unwrap());
    TITLE.captures(text).map(|c| format!("Q{} {}", &c[1], &c[2]))
}

/// An apartment REIT's portfolio by market (Equity Residential's
/// "Markets/Metro Areas Properties Units NOI Rate" table): each market's
/// apartment units and average monthly rental rate. Subtotals and the total
/// are left out.
pub fn rents_by_market(text: &str) -> Vec<MarketMetric> {
    static TABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Markets/Metro Areas Properties Units NOI Rate (.{0,2000}?) Total ").unwrap());
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z][A-Za-z.,'/ ]*?) (\d{1,3}) (\d{1,3}(?:,\d{3})*) \d{1,3}\.\d % \$? ?(\d{1,2},\d{3}|\d{3,4})").unwrap());
    let Some(t) = TABLE.captures(text) else { return Vec::new() };
    let mut out = Vec::new();
    let table = &t[1];
    for r in ROW.captures_iter(table) {
        let start = r.get(1).unwrap().start();
        // A subtotal ("Subtotal – Southern California") is the markets above it.
        let before = &table[table.floor_char_boundary(start.saturating_sub(14))..start];
        let market = r[1].trim().to_string();
        if market.is_empty() || market.contains("Subtotal") || before.contains("Subtotal") { continue }
        let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
        if let (Some(units), Some(rent)) = (num(&r[3]), num(&r[4])) {
            out.push(MarketMetric { market: market.clone(), name: "units", value: units });
            out.push(MarketMetric { market, name: "average_rent", value: rent });
        }
    }
    out
}

#[cfg(test)]
mod market_tests {
    use super::*;

    #[test]
    fn equity_residentials_markets() {
        let text = "2nd Quarter 2026 Earnings Release Markets/Metro Areas Properties Units NOI Rate Los Angeles 55 14,035 15.5 % $ 3,021 Orange County 12 3,718 4.8 % 3,056 \
                    Subtotal – Southern California 77 19,978 23.4 % 3,063 New York 34 8,685 14.3 % 4,942 Dallas/Austin 16 4,972 2.6 % 1,902 Total 312 85,520 100.0 % $ 3,138 Properties";
        assert_eq!(release_period(text).as_deref(), Some("Q2 2026"));
        let m = rents_by_market(text);
        let rent = |market: &str| m.iter().find(|x| x.market == market && x.name == "average_rent").map(|x| x.value);
        assert_eq!(rent("Los Angeles"), Some(3_021.0));
        assert_eq!(rent("New York"), Some(4_942.0));
        assert_eq!(rent("Dallas/Austin"), Some(1_902.0));
        assert_eq!(rent("Southern California"), None);
        assert_eq!(m.len(), 8);
    }
}

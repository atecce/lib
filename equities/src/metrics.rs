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
//! - The automakers' vehicles produced, delivered and shipped to dealers,
//!   from their 10-Qs and 10-Ks (`read_filing`).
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

/// The automakers' vehicles, from their 10-Qs' and 10-Ks' own text (the
/// filing's primary document, not a release): each a quarter ("Q3 2026"),
/// a year to date ("Q1–Q3 2026") or a year ("Q1–Q4 2026"), in vehicles;
/// `quarters` turns the totals into quarters.
///
/// - Tesla, Rivian, Lucid: vehicles produced and delivered. Tesla gives the
///   year to date ("In 2026, we produced approximately 1.32 million consumer
///   vehicles and delivered approximately 1.32 million consumer vehicles
///   through the third quarter"); Rivian and Lucid the quarter ("During the
///   three months ended September 30, 2026, we produced 19,751 vehicles and
///   delivered 19,248 vehicles").
/// - GM: wholesale vehicle sales, its table's total ("vehicles in
///   thousands"), the quarter's or the year's.
/// - Ford: wholesale units, the sum of its segments' (Ford Blue, Model e,
///   Pro, from 2023), the quarter's or the year's.
///
/// Wholesale is what a maker ships to its dealers; what a maker built and
/// hasn't delivered (production less deliveries) is its own inventory's
/// change. Neither GM nor Ford reports production or dealer stocks in its
/// filings.
pub fn read_filing(text: &str) -> Vec<Metric> {
    let mut out = Vec::new();
    out.extend(produced_and_delivered(text));
    out.extend(gm_wholesale(text));
    out.extend(ford_wholesale(text));
    out
}

fn quarter_of_month(month: &str) -> Option<u32> {
    Some(match &month.to_lowercase()[..3] { "mar" => 1, "jun" => 2, "sep" => 3, "dec" => 4, _ => return None })
}

/// "1,220,000", "1.32 million", "408 thousand" → vehicles.
fn vehicles(number: &str, scale: Option<&str>) -> Option<f64> {
    let n: f64 = number.replace(',', "").parse().ok()?;
    Some(n * match scale.map(|s| s.to_lowercase()) { Some(s) if s == "million" => 1e6, Some(s) if s == "thousand" => 1e3, _ => 1.0 })
}

fn produced_and_delivered(text: &str) -> Vec<Metric> {
    // Tesla's year to date, or the first half; "through the third quarter",
    // or nothing for the year.
    static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)In (?:the (first half) of )?(20\d\d), we (?:have )?produced (?:approximately )?([\d,.]+)(?: (million|thousand))? (?:consumer )?vehicles and delivered (?:approximately )?([\d,.]+)(?: (million|thousand))? (?:consumer )?vehicles(?:[^.]*?through the (first|second|third) quarter)?[^.]*\."
    ).unwrap());
    // Rivian's and Lucid's quarter, or (Rivian, to 2025) the year to date.
    static MONTHS: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)During (?:the )?(three|six|nine) months ended (\w+) \d{1,2}, (20\d\d), we produced ([\d,]+) vehicles and delivered ([\d,]+) vehicles\."
    ).unwrap());
    static YEAR_ENDED: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)(?:During the year ended December 31, (20\d\d), we produced ([\d,]+) vehicles and delivered ([\d,]+) vehicles|We produced ([\d,]+) and delivered ([\d,]+) vehicles for the full year (20\d\d))\."
    ).unwrap());
    let mut out = Vec::new();
    let mut push = |period: String, produced: f64, delivered: f64, sentence: &str| {
        out.push(Metric { name: "vehicles_produced", period: period.clone(), value: produced, sentence: sentence.to_string() });
        out.push(Metric { name: "vehicles_delivered", period, value: delivered, sentence: sentence.to_string() });
    };
    for c in YEAR.captures_iter(text) {
        let through = if c.get(1).is_some() { 2 } else {
            match c.get(7).map(|m| m.as_str().to_lowercase()) { Some(q) if q == "first" => 1, Some(q) if q == "second" => 2, Some(q) if q == "third" => 3, _ => 4 }
        };
        let (Some(p), Some(d)) = (vehicles(&c[3], c.get(4).map(|m| m.as_str())), vehicles(&c[5], c.get(6).map(|m| m.as_str()))) else { continue };
        let period = if through == 1 { format!("Q1 {}", &c[2]) } else { format!("Q1–Q{} {}", through, &c[2]) };
        push(period, p, d, c.get(0).unwrap().as_str().trim());
    }
    for c in MONTHS.captures_iter(text) {
        let (Some(q), Some(p), Some(d)) = (quarter_of_month(&c[2]), vehicles(&c[4], None), vehicles(&c[5], None)) else { continue };
        let period = if c[1].eq_ignore_ascii_case("three") { format!("Q{} {}", q, &c[3]) } else { format!("Q1–Q{} {}", q, &c[3]) };
        push(period, p, d, c.get(0).unwrap().as_str().trim());
    }
    for c in YEAR_ENDED.captures_iter(text) {
        let (y, p, d) = match c.get(1) {
            Some(y) => (y.as_str(), &c[2], &c[3]),
            None => (&c[6], &c[4], &c[5]),
        };
        let (Some(p), Some(d)) = (vehicles(p, None), vehicles(d, None)) else { continue };
        push(format!("Q1–Q4 {}", y), p, d, c.get(0).unwrap().as_str().trim());
    }
    out
}

fn gm_wholesale(text: &str) -> Option<Metric> {
    static TABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)summarizes (?:total )?wholesale vehicle sales[^:]*\(vehicles in thousands\): (?:Three Months Ended (?:(?:Six|Nine) Months Ended )?(\w+) \d{1,2}, (20\d\d)|Years Ended December 31, (20\d\d))[^%]*?%.*?\bTotal ([\d,]+) [\d.]+ %"
    ).unwrap());
    let c = TABLE.captures(text)?;
    let value = vehicles(&c[4], Some("thousand"))?;
    let period = match (c.get(1), c.get(2), c.get(3)) {
        (Some(m), Some(y), _) => format!("Q{} {}", quarter_of_month(m.as_str())?, y.as_str()),
        (_, _, Some(y)) => format!("Q1–Q4 {}", y.as_str()),
        _ => return None,
    };
    let sentence: String = c.get(0).unwrap().as_str().chars().take(400).collect();
    Some(Metric { name: "wholesale_units", period, value, sentence })
}

fn ford_wholesale(text: &str) -> Option<Metric> {
    // "Ford Blue Segment Third Quarter First Nine Months Key Metrics 2025
    // 2026 H / (L) 2025 2026 H / (L) Wholesale Units (000) (a) 733 657 …":
    // the year before, then this one. A 10-K: "Ford Blue Segment 2024 2025
    // H / (L) Key Metrics Wholesale Units (000) (a) 2,862 2,728 (133)", the
    // year's first (the table of the year before follows).
    static SEGMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"Ford (Blue|Model e|Pro) Segment (?:(First|Second|Third|Fourth) Quarter (?:First (?:Half|Nine Months) )?Key Metrics 20\d\d (20\d\d)|20\d\d (20\d\d) H / \(L\) Key Metrics)[^W]*?Wholesale Units \(000\)(?: \(\w\))? [\d,]+ ([\d,]+)"
    ).unwrap());
    let mut seen = std::collections::BTreeSet::new();
    let (mut total, mut period, mut parts) = (0.0, None::<String>, Vec::new());
    for c in SEGMENT.captures_iter(text) {
        let p = match (c.get(2), c.get(3), c.get(4)) {
            (Some(q), Some(y), _) => format!("Q{} {}", match q.as_str() { "First" => 1, "Second" => 2, "Third" => 3, _ => 4 }, y.as_str()),
            (_, _, Some(y)) => format!("Q1–Q4 {}", y.as_str()),
            _ => continue,
        };
        // Each segment once, all in the first table's period.
        if period.as_ref().is_some_and(|q| *q != p) || !seen.insert(c[1].to_string()) { continue }
        period = Some(p);
        total += vehicles(&c[5], Some("thousand"))?;
        parts.push(format!("Ford {} {}", &c[1], &c[5]));
    }
    (seen.len() == 3).then(|| Metric { name: "wholesale_units", period: period.unwrap(), value: total,
        sentence: format!("Wholesale units (000), the segments' sum: {}", parts.join(", ")) })
}

/// Quarters from a metric's values by period (as `read_filing` writes
/// them): each quarter given, and each one a year-to-date total implies
/// (the total less the quarters before it, given or implied), as
/// (period, value, the totals it came from).
pub fn quarters(values: &[(String, f64)]) -> Vec<(String, f64, String)> {
    use std::collections::BTreeMap;
    // year → quarter → total through it.
    let mut through: BTreeMap<i32, BTreeMap<u32, f64>> = BTreeMap::new();
    let mut single: BTreeMap<(i32, u32), f64> = BTreeMap::new();
    for (p, v) in values {
        let Some((q, y)) = p.rsplit_once(' ') else { continue };
        let Ok(y) = y.parse::<i32>() else { continue };
        if let Some(last) = q.strip_prefix("Q1–Q").and_then(|n| n.parse::<u32>().ok()) {
            through.entry(y).or_default().insert(last, *v);
        } else if let Some(n) = q.strip_prefix('Q').and_then(|n| n.parse::<u32>().ok()) {
            single.insert((y, n), *v);
            if n == 1 { through.entry(y).or_default().insert(1, *v); }
        }
    }
    // A year's totals from its quarters, where they run from Q1.
    for (&(y, n), _) in &single {
        if (1..=n).all(|k| single.contains_key(&(y, k))) {
            let sum: f64 = (1..=n).map(|k| single[&(y, k)]).sum();
            through.entry(y).or_default().entry(n).or_insert(sum);
        }
    }
    let mut out = Vec::new();
    for (&y, totals) in &through {
        for (&n, &total) in totals {
            if single.contains_key(&(y, n)) { continue }
            let from = if n == 1 { Some(0.0) } else { totals.get(&(n - 1)).copied() };
            if let Some(before) = from {
                let source = if n == 1 { format!("Q1 {}", y) } else { format!("Q1–Q{} {} less Q1–Q{} {}", n, y, n - 1, y) };
                out.push((format!("Q{} {}", n, y), total - before, source));
            }
        }
    }
    out
}

#[cfg(test)]
mod vehicle_tests {
    use super::*;

    fn get<'a>(m: &'a [Metric], name: &str) -> Vec<(&'a str, f64)> {
        m.iter().filter(|x| x.name == name).map(|x| (x.period.as_str(), x.value)).collect()
    }

    #[test]
    fn teslas_year_to_date() {
        let m = read_filing("Highlights In 2026, we produced approximately 1.32 million consumer vehicles and delivered approximately 1.32 million consumer vehicles through the third quarter. We");
        assert_eq!(get(&m, "vehicles_produced"), vec![("Q1–Q3 2026", 1.32e6)]);
        let m = read_filing("In 2024, we produced approximately 1,773,000 consumer vehicles and delivered approximately 1,789,000 consumer vehicles. Next");
        assert_eq!(get(&m, "vehicles_delivered"), vec![("Q1–Q4 2024", 1_789_000.0)]);
        let m = read_filing("In 2026, we produced approximately 408 thousand consumer vehicles and delivered approximately 358 thousand consumer vehicles through the first quarter.");
        assert_eq!(get(&m, "vehicles_produced"), vec![("Q1 2026", 408_000.0)]);
        let m = read_filing("In 2022, we have produced 563,987 vehicles and delivered 564,743 vehicles through the second quarter, despite ongoing supply chain challenges and factory shutdowns.");
        assert_eq!(get(&m, "vehicles_delivered"), vec![("Q1–Q2 2022", 564_743.0)]);
        let m = read_filing("In the first half of 2020, we produced 184,944 vehicles and delivered 179,387 vehicles, including our one millionth cumulatively delivered vehicle in the second quarter.");
        assert_eq!(get(&m, "vehicles_produced"), vec![("Q1–Q2 2020", 184_944.0)]);
    }

    #[test]
    fn rivians_quarter() {
        let m = read_filing("Automotive Segment During the three months ended September 30, 2026, we produced 19,751 vehicles and delivered 19,248 vehicles. During the nine months ended September 30, 2026, we produced 42,600 vehicles and delivered 41,807 vehicles.");
        assert_eq!(get(&m, "vehicles_produced"), vec![("Q3 2026", 19_751.0), ("Q1–Q3 2026", 42_600.0)]);
        assert_eq!(get(&m, "vehicles_delivered"), vec![("Q3 2026", 19_248.0), ("Q1–Q3 2026", 41_807.0)]);
        let m = read_filing("During the nine months ended September 30, 2024, we produced 36,749 vehicles and delivered 37,396 vehicles.");
        assert_eq!(get(&m, "vehicles_produced"), vec![("Q1–Q3 2024", 36_749.0)]);
        let m = read_filing("Automotive Segment During three months ended March 31, 2026, we produced 10,236 vehicles and delivered 10,365 vehicles.");
        assert_eq!(get(&m, "vehicles_delivered"), vec![("Q1 2026", 10_365.0)]);
        let m = read_filing("During the year ended December 31, 2024, we produced 49,476 vehicles and delivered 51,579 vehicles.");
        assert_eq!(get(&m, "vehicles_delivered"), vec![("Q1–Q4 2024", 51_579.0)]);
        let m = read_filing("We produced 1,015 and delivered 920 vehicles for the full year 2021.");
        assert_eq!(get(&m, "vehicles_produced"), vec![("Q1–Q4 2021", 1_015.0)]);
    }

    #[test]
    fn gms_wholesale_table() {
        let m = read_filing("The following table summarizes wholesale vehicle sales by our Automotive operations (vehicles in thousands): Three Months Ended Nine Months Ended September 30, 2026 September 30, 2025 September 30, 2026 September 30, 2025 GMNA 870 84.6 % 840 86.0 % 2,511 86.1 % 2,516 87.9 % GMI 159 15.4 % 137 14.0 % 407 13.9 % 346 12.1 % Total 1,028 100.0 % 977 100.0 % 2,917 100.0 % 2,862 100.0 %");
        assert_eq!(get(&m, "wholesale_units"), vec![("Q3 2026", 1_028_000.0)]);
        let m = read_filing("The following table summarizes wholesale vehicle sales by our Automotive operations (vehicles in thousands): Years Ended December 31, 2025 2024 2023 GMNA 3,296 86.8 % 3,464 86.4 % 3,147 83.5 % GMI 503 13.2 % 547 13.6 % 621 16.5 % Total 3,799 100.0 % 4,010 100.0 % 3,768 100.0 %");
        assert_eq!(get(&m, "wholesale_units"), vec![("Q1–Q4 2025", 3_799_000.0)]);
    }

    #[test]
    fn fords_segments_summed() {
        let m = read_filing("Ford Blue Segment Third Quarter First Nine Months Key Metrics 2025 2026 H / (L) 2025 2026 H / (L) Wholesale Units (000) (a) 733 657 (76) 2,016 1,880 (137) Revenue x. Ford Model e Segment Third Quarter First Nine Months Key Metrics 2025 2026 H / (L) 2025 2026 H / (L) Wholesale Units (000) 50 34 (16) 141 97 (44) Revenue y. Ford Pro Segment Third Quarter First Nine Months Key Metrics 2025 2026 H / (L) 2025 2026 H / (L) Wholesale Units (000) (a) 373 358 (15) 1,154 1,046 (108)");
        assert_eq!(get(&m, "wholesale_units"), vec![("Q3 2026", 1_049_000.0)]);
        let m = read_filing("Ford Blue Segment 2024 2025 H / (L) Key Metrics Wholesale Units (000) (a) 2,862 2,728 (133) x Ford Model e Segment 2024 2025 H / (L) Key Metrics Wholesale Units (000) 105 178 73 y Ford Pro Segment 2024 2025 H / (L) Key Metrics Wholesale Units (000) (a) 1,503 1,488 (14) z Ford Blue Segment 2023 2024 H / (L) Key Metrics Wholesale Units (000) (a) 2,920 2,862 (58)");
        assert_eq!(get(&m, "wholesale_units"), vec![("Q1–Q4 2025", 4_394_000.0)]);
    }

    #[test]
    fn quarters_from_the_totals() {
        let v = |p: &str, x: f64| (p.to_string(), x);
        // Tesla: Q1 given, then totals through Q2, Q3 and the year.
        let q = quarters(&[v("Q1 2024", 433.0), v("Q1–Q2 2024", 844.0), v("Q1–Q3 2024", 1314.0), v("Q1–Q4 2024", 1773.0)]);
        let got: Vec<(&str, f64)> = q.iter().map(|(p, x, _)| (p.as_str(), *x)).collect();
        assert_eq!(got, vec![("Q2 2024", 411.0), ("Q3 2024", 470.0), ("Q4 2024", 459.0)]);
        // GM: three quarters given, the year's total; Q4 is the rest.
        let q = quarters(&[v("Q1 2025", 900.0), v("Q2 2025", 950.0), v("Q3 2025", 1000.0), v("Q1–Q4 2025", 3800.0)]);
        assert_eq!(q.iter().map(|(p, x, _)| (p.as_str(), *x)).collect::<Vec<_>>(), vec![("Q4 2025", 950.0)]);
        // A quarter missing: nothing implied past it.
        assert!(quarters(&[v("Q1 2025", 900.0), v("Q3 2025", 1000.0), v("Q1–Q4 2025", 3800.0)]).is_empty());
    }
}

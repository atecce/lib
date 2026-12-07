//! What companies say about their people, read from their filings' text:
//! no standard requires the cost of labor, so it's gathered where the
//! rules make it appear.
//!
//! - **Headcount:** since November 2020 Regulation S-K Item 101(c) asks a
//!   10-K for a description of human capital "including the number of
//!   persons employed". Few tag it (dei:EntityNumberOfEmployees); nearly all
//!   write it, in Item 1: "As of January 31, 2026, we had approximately
//!   76,000 full-time employees."
//! - **Median pay:** since 2018 Item 402(u) (the Dodd-Frank pay ratio)
//!   makes a proxy statement give the annual total compensation of the
//!   median employee and its ratio to the chief executive's. Median pay
//!   times headcount is a first measure of what a company spends on people.
//!
//! Pure: the caller fetches the documents; these find the sentences and
//! the figures in them, keeping the sentence as the evidence.

use regex::Regex;
use std::sync::LazyLock;

/// The visible text of an HTML document, whitespace collapsed.
pub fn text_of_html(html: &str) -> String {
    let doc = scraper::Html::parse_document(html);
    let mut out = String::with_capacity(html.len() / 4);
    for t in doc.root_element().text() {
        out.push_str(t);
        out.push(' ');
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text in sentences, roughly: split after a period, question or
/// exclamation mark followed by a space and a capital or a quote.
fn sentences(text: &str) -> Vec<&str> {
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[.!?]\s+["“A-Z(]"#).unwrap());
    let mut out = Vec::new();
    let mut start = 0;
    for m in END.find_iter(text) {
        let end = m.start() + 1;
        out.push(text[start..end].trim());
        // The next sentence starts at the match's last character, which may
        // be more than a byte (a curly quote).
        start = m.end() - m.as_str().chars().last().map_or(1, char::len_utf8);
    }
    out.push(text[start..].trim());
    out
}

fn number(s: &str) -> Option<f64> {
    s.replace(',', "").parse::<f64>().ok()
}

/// A headcount found, and the sentence it was in.
#[derive(Clone, Debug, PartialEq)]
pub struct Headcount {
    pub employees: f64,
    pub sentence: String,
}

/// The number of employees a 10-K states: the first sentence in its human
/// capital section (else anywhere) that has a company having, employing or
/// counting a number of employees, people or the like. Not a share ("40% of
/// our employees"), not a year.
pub fn headcount(text: &str) -> Option<Headcount> {
    static COUNT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(\d{1,3}(?:,\d{3})+|\d{2,7})\s+(?:(?:full[- ]time|part[- ]time|regular|permanent|total|global|worldwide)\s+)*(?:equivalent\s+)?(?:employees|people|team ?members|associates|colleagues|personnel|workers|staff|full[- ]time equivalents|FTEs)\b"
    ).unwrap());
    static EMPLOYED: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:employ(?:ed|s)|workforce (?:of|was|totaled|consisted of)|headcount (?:of|was|totaled))\s+(?:a total of\s+)?(?:approximately|about|over|more than|nearly|roughly|around)?\s*(\d{1,3}(?:,\d{3})+|\d{2,7})\b"
    ).unwrap());
    static STATES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(had|have|has|employ|employed|workforce|headcount|total of|consisted)\b").unwrap());
    let lower = text.to_lowercase();
    let start = lower.find("human capital").unwrap_or(0);
    let find = |from: usize| -> Option<Headcount> {
        for s in sentences(&text[from..]) {
            if !STATES.is_match(s) { continue }
            let found = COUNT.captures_iter(s).map(|c| c.get(1).unwrap())
                .chain(EMPLOYED.captures_iter(s).map(|c| c.get(1).unwrap()))
                .filter(|m| !s[m.end()..].trim_start().starts_with('%') && !s[..m.start()].trim_end().ends_with('$'))
                .filter_map(|m| {
                    let n = number(m.as_str())?;
                    // A year written plain isn't a headcount.
                    let year = !m.as_str().contains(',') && (1900.0..=2100.0).contains(&n);
                    (!year && n >= 10.0).then_some((m.start(), n))
                })
                .min_by_key(|(at, _)| *at);
            if let Some((_, n)) = found {
                return Some(Headcount { employees: n, sentence: s.to_string() });
            }
        }
        None
    };
    find(start).or_else(|| if start > 0 { find(0) } else { None })
}

/// The pay ratio disclosure, as found.
#[derive(Clone, Debug, PartialEq)]
pub struct PayRatio {
    /// The median employee's annual total compensation, in dollars.
    pub median_pay: Option<f64>,
    /// The chief executive's pay over the median's ("312 to 1").
    pub ratio: Option<f64>,
    pub sentence: String,
}

/// The median employee's pay and the pay ratio a proxy statement gives:
/// from the sentences about the median employee's compensation, the dollar
/// amount below $2 million nearest after "median" (the CEO's is the larger
/// one), and an "N to 1" or "N:1".
pub fn pay_ratio(text: &str) -> Option<PayRatio> {
    static DOLLARS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\s?(\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?)").unwrap());
    static RATIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(\d{1,3}(?:,\d{3})+|\d+(?:\.\d+)?)\s*(?:to|:)\s*1\b").unwrap());
    let (mut median_pay, mut ratio, mut evidence) = (None, None, Vec::new());
    for s in sentences(text) {
        let l = s.to_lowercase();
        if !l.contains("median") { continue }
        // About the median employee, not any median ("median practices"
        // for directors' retainers).
        let about = ["median employee", "median of the annual total compensation", "median annual total compensation", "median compensated employee"]
            .iter().filter_map(|p| l.find(p)).min();
        if let (None, Some(at), true) = (median_pay, about, l.contains("compensation")) {
            // The amount nearest the phrase, either side (a table puts it
            // after the label, some sentences before), the larger CEO's left out.
            let pay = DOLLARS.captures_iter(s).filter_map(|c| {
                let m = c.get(1).unwrap();
                let n = number(m.as_str())?;
                (1_000.0..2_000_000.0).contains(&n).then_some((m.start().abs_diff(at), n))
            }).min_by_key(|(d, _)| *d).map(|(_, n)| n);
            if pay.is_some() {
                median_pay = pay;
                evidence.push(s.to_string());
            }
        }
        if ratio.is_none() && (l.contains("ratio") || l.contains("to 1")) {
            if let Some(n) = RATIO.captures(s).and_then(|c| number(c.get(1).unwrap().as_str())).filter(|n| *n >= 1.0) {
                ratio = Some(n);
                if !evidence.iter().any(|e| e == s) { evidence.push(s.to_string()) }
            }
        }
        if median_pay.is_some() && ratio.is_some() { break }
    }
    (median_pay.is_some() || ratio.is_some()).then(|| PayRatio { median_pay, ratio, sentence: evidence.join(" … ") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headcounts_as_10ks_write_them() {
        let cases = [
            ("Item 1. Business. Human Capital. As of January 31, 2026, we had approximately 76,453 full-time employees. Of these, 40% were in engineering.", 76_453.0),
            ("Human capital resources. As of September 27, 2025, the Company had approximately 166,000 full-time equivalent employees.", 166_000.0),
            ("Our people. We employed approximately 36,000 people in 38 countries as of January 25, 2026.", 36_000.0),
            ("Employees. As of December 31, 2025, our workforce consisted of 2,300 employees, compared with 2,100 in 2024.", 2_300.0),
            ("Human Capital. In 2025, 65% of our employees worked remotely. At year end we had 18,200 employees.", 18_200.0),
        ];
        for (text, want) in cases {
            let h = headcount(text).unwrap_or_else(|| panic!("none in {:?}", text));
            assert_eq!(h.employees, want, "{:?}", h.sentence);
        }
        // A share and a year aren't headcounts; nothing here is.
        assert_eq!(headcount("In 2025, 40% of our employees took training."), None);
    }

    #[test]
    fn median_pay_and_the_ratio() {
        let text = "Pay Ratio. For 2025, the median of the annual total compensation of all employees other than our CEO was $192,345. \
                    The annual total compensation of our CEO was $24,500,000. \
                    Based on this information, the ratio of the CEO's annual total compensation to the median employee's was approximately 127 to 1.";
        let p = pay_ratio(text).unwrap();
        assert_eq!(p.median_pay, Some(192_345.0));
        assert_eq!(p.ratio, Some(127.0));
        let p = pay_ratio("Our CEO pay ratio for fiscal 2025 was 312:1, and our median employee's annual total compensation was $148,000.").unwrap();
        assert_eq!((p.median_pay, p.ratio), (Some(148_000.0), Some(312.0)));
        // A director's retainer "aligned with median practices" isn't it; a
        // table's label then amount is.
        let p = pay_ratio("Director compensation was adjusted to align with peer and median practices, raising the retainer from $15,000 to $20,000. \
                           Annual total compensation of median employee $ 109,304 Ratio 254:1").unwrap();
        assert_eq!((p.median_pay, p.ratio), (Some(109_304.0), Some(254.0)));
    }

    #[test]
    fn sentences_split_before_a_curly_quote() {
        let s = sentences("We said so. “Quoted” and then. Next one.");
        assert_eq!(s, vec!["We said so.", "“Quoted” and then.", "Next one."]);
    }

    #[test]
    fn html_to_text() {
        assert_eq!(text_of_html("<html><body><p>We had <b>5,000</b>\n employees.</p></body></html>"), "We had 5,000 employees.");
    }
}

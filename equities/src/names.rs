//! Company names matched across sources that spell them differently
//! ("Allergan" in Wikipedia, "ALLERGAN INC" at the SEC): a name's key, its
//! words without case, punctuation, the words of legal form and the SEC's
//! state tags (/DE/, /NEW/); and a filer found for a company by its key and
//! by when it was still filing.

use chrono::NaiveDate;

/// Words that say a company's legal form, not which company it is.
const FORM_WORDS: &[&str] = &[
    "THE", "INC", "INCORPORATED", "CORP", "CORPORATION", "CO", "COMPANY", "COMPANIES", "LTD", "LIMITED",
    "PLC", "LLC", "LP", "LLP", "NV", "SA", "AG", "SE", "HOLDINGS", "HOLDING", "GROUP", "TRUST", "AND",
];

/// A name's key: upper case, the SEC's tags (`/DE/`) and parentheses
/// dropped, `&` as AND, punctuation as spaces, the words of legal form
/// left out, the rest joined by single spaces.
pub fn key(name: &str) -> String {
    let mut s = String::with_capacity(name.len());
    let mut depth = 0;
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '(' => depth += 1,
            ')' => depth = (depth - 1).max(0),
            // An SEC tag: /DE/, /NEW/, /MD/.
            '/' => { for n in chars.by_ref() { if n == '/' { break } } s.push(' ') }
            _ if depth > 0 => {}
            '&' => s.push_str(" AND "),
            c if c.is_alphanumeric() => s.extend(c.to_uppercase()),
            '\'' | '\u{2019}' | '.' => {}
            _ => s.push(' '),
        }
    }
    // Runs of single letters as one word: "V F" as VF, "C R" as CR.
    let mut words: Vec<String> = Vec::new();
    for w in s.split_whitespace().filter(|w| !FORM_WORDS.contains(w)) {
        match words.last_mut() {
            Some(last) if w.len() == 1 && last.chars().all(|c| c.is_alphabetic()) && last.len() < 4 && last_single(last) => last.push_str(w),
            _ => words.push(w.to_string()),
        }
    }
    words.join(" ")
}

/// Whether a word so far is only joined single letters (V, VF).
fn last_single(w: &str) -> bool { w.len() <= 3 && w.chars().all(|c| c.is_ascii_uppercase()) }

/// Whether a name is a partnership's or an LLC's, as a listed company's
/// subsidiaries often are.
fn subsidiary(name: &str) -> bool {
    let n = name.to_uppercase().replace('.', "");
    n.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "LP" | "LLC" | "LLP"))
}

/// Two keys the same in any order ("BARD CR", "CR BARD").
fn same(a: &str, b: &str) -> bool {
    let mut x: Vec<&str> = a.split(' ').collect();
    let mut y: Vec<&str> = b.split(' ').collect();
    x.sort_unstable();
    y.sort_unstable();
    x == y
}

/// An SEC filer as EDGAR's submissions list it.
#[derive(Clone, Debug, PartialEq)]
pub struct Filer {
    pub cik: u64,
    pub name: String,
    /// Its first and last annual or quarterly report.
    pub first: NaiveDate,
    pub last: NaiveDate,
    /// The names it had before, oldest first.
    pub former: Vec<String>,
    /// Its tickers today (none, once gone).
    pub tickers: Vec<String>,
}

/// How a company was matched.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// One filer with the same key, filing then.
    One(u64),
    /// Several filing then: the one whose last report came soonest after.
    Nearest(u64),
    /// None with the same key: the one filer filing then whose key starts
    /// with the company's (or the company's with its).
    Prefix(u64),
    None,
}

impl Found {
    pub fn cik(&self) -> Option<u64> {
        match self { Found::One(c) | Found::Nearest(c) | Found::Prefix(c) => Some(*c), Found::None => None }
    }
}

/// The filer that was `name` on `date`: the same key (its name now or a
/// former one, its words in any order), and still reporting
/// within `slack` days before the date (a company's last report comes
/// before it leaves).
pub fn find(name: &str, ticker: &str, date: NaiveDate, filers: &[Filer], slack: i64) -> Found {
    let k = key(name);
    if k.is_empty() { return Found::None }
    // Only the last report: the first, the submissions list being cut at
    // a filer's latest thousand filings, comes years late for busy ones.
    let then = |f: &&Filer| f.last >= date - chrono::Duration::days(slack);
    // A name a filer has now before one it had once (Park Hotels was
    // "Hilton Worldwide"; Citigroup, "Travelers Group").
    let now: Vec<&Filer> = filers.iter().filter(then).filter(|f| same(&key(&f.name), &k)).collect();
    let once: Vec<&Filer> = filers.iter().filter(then).filter(|f| f.former.iter().any(|n| same(&key(n), &k))).collect();
    for named in [now, once] {
        match named.len() {
            1 => return Found::One(named[0].cik),
            // One already filing then (not Navient Holdings, formed in 2026, for
            // the Navient that left in 2018), the one still trading under the
            // ticker (a parent, not its
            // subsidiary of the same name: American Airlines Group, not
            // American Airlines, Inc.), the company before its partnership or
            // LLC (Host Hotels' L.P.), then the last report nearest the day.
            n if n > 1 => return Found::Nearest(named.iter().min_by_key(|f| (f.first > date, !f.tickers.iter().any(|t| t == ticker), subsidiary(&f.name), (f.last - date).num_days().abs())).unwrap().cik),
            _ => {}
        }
    }
    let word_prefix = |a: &str, b: &str| a.len() > b.len() && a.starts_with(b) && a.as_bytes()[b.len()] == b' ';
    // By current names only: a former name's prefix finds strangers (FedNat
    // was "21st Century Holding", not 21st Century Fox).
    let near: Vec<&Filer> = filers.iter().filter(then).filter(|f| { let fk = key(&f.name); word_prefix(&fk, &k) || word_prefix(&k, &fk) }).collect();
    if near.len() == 1 { Found::Prefix(near[0].cik) } else { Found::None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    #[test]
    fn keys_ignore_form_case_and_tags() {
        assert_eq!(key("ALLERGAN INC"), "ALLERGAN");
        assert_eq!(key("Allergan plc"), "ALLERGAN");
        assert_eq!(key("MONSANTO CO /NEW/"), "MONSANTO");
        assert_eq!(key("The Goldman Sachs Group, Inc."), "GOLDMAN SACHS");
        assert_eq!(key("AT&T Inc."), "ATT");
        assert_eq!(key("Johnson & Johnson"), "JOHNSON JOHNSON");
        assert_eq!(key("Dr Pepper Snapple Group"), "DR PEPPER SNAPPLE");
        assert_eq!(key("Alphabet Inc. (Class A)"), "ALPHABET");
        assert_eq!(key("McDonald's"), "MCDONALDS");
        assert_eq!(key("V F CORP"), "VF");
        assert_eq!(key("VF Corporation"), "VF");
        assert!(same(&key("BARD C R INC /NJ/"), &key("CR Bard")));
    }

    #[test]
    fn the_filer_still_reporting_then_wins() {
        let filers = vec![
            Filer { cik: 850693, name: "ALLERGAN INC".into(), first: day(2011, 8, 3), last: day(2015, 2, 19), former: vec![], tickers: vec![] },
            Filer { cik: 1578845, name: "Allergan plc".into(), first: day(2013, 10, 31), last: day(2020, 5, 7), former: vec![], tickers: vec![] },
            Filer { cik: 1110783, name: "MONSANTO CO /NEW/".into(), first: day(2012, 1, 6), last: day(2018, 4, 5), former: vec![], tickers: vec![] },
            Filer { cik: 2, name: "WESTERN DIGITAL TECHNOLOGIES INC".into(), first: day(2012, 1, 6), last: day(2018, 4, 5), former: vec![], tickers: vec![] },
        ];
        // Allergan Inc. left in March 2015 (Actavis bought it); Allergan plc in 2020.
        assert_eq!(find("Allergan", "", day(2015, 3, 23), &filers, 120), Found::Nearest(850693));
        assert_eq!(find("Allergan", "", day(2020, 5, 11), &filers, 120), Found::One(1578845));
        assert_eq!(find("Monsanto", "", day(2018, 6, 7), &filers, 120), Found::One(1110783));
        assert_eq!(find("Allergan", "", day(2024, 1, 1), &filers, 120), Found::None);
        // "Holdings" is legal form: the same company.
        assert_eq!(find("Monsanto Holdings", "", day(2018, 6, 7), &filers, 120), Found::One(1110783));
        assert_eq!(find("Western Digital", "", day(2018, 6, 7), &filers, 120), Found::Prefix(2));
        // Bemis by its former name, the filer since renamed.
        let renamed = vec![Filer { cik: 11199, name: "Amcor Flexibles North America, Inc.".into(), first: day(2009, 2, 27), last: day(2019, 4, 26), former: vec!["BEMIS CO INC".into()], tickers: vec![] }];
        assert_eq!(find("Bemis", "", day(2019, 6, 11), &renamed, 120), Found::One(11199));
        // The parent trading under the ticker, not its subsidiary of the same name.
        let airline = vec![
            Filer { cik: 4515, name: "AMERICAN AIRLINES, INC.".into(), first: day(2009, 1, 1), last: day(2026, 10, 1), former: vec![], tickers: vec![] },
            Filer { cik: 6201, name: "American Airlines Group Inc.".into(), first: day(2009, 1, 1), last: day(2026, 10, 1), former: vec![], tickers: vec!["AAL".into()] },
        ];
        assert_eq!(find("American Airlines Group", "AAL", day(2024, 9, 23), &airline, 120), Found::Nearest(6201));
        // One filing then before one formed since, ticker or not.
        let navient = vec![
            Filer { cik: 2152623, name: "Navient Holdings, Inc.".into(), first: day(2026, 11, 4), last: day(2026, 11, 4), former: vec![], tickers: vec!["NAVI".into()] },
            Filer { cik: 1593538, name: "Navient LLC".into(), first: day(2014, 5, 9), last: day(2026, 8, 7), former: vec!["NAVIENT CORP".into()], tickers: vec![] },
        ];
        assert_eq!(find("Navient", "NAVI", day(2018, 6, 18), &navient, 400), Found::Nearest(1593538));
        // No prefix match through a former name.
        let fednat = vec![Filer { cik: 1069996, name: "FedNat Holding Co".into(), first: day(2009, 1, 1), last: day(2022, 1, 1), former: vec!["21ST CENTURY HOLDING CO".into()], tickers: vec![] }];
        assert_eq!(find("21st Century Fox", "TFCF", day(2019, 3, 20), &fednat, 400), Found::None);
    }
}

//! The S&P 500 as it stood on any day: Wikipedia's list of its current
//! members ("List of S&P 500 companies", with each member's CIK) and its
//! table of changes ("Historical components of the S&P 500": each
//! addition and removal, dated), read from their wikitext, which needs no
//! key. Membership on a day is today's list with every later change undone,
//! newest first.
//!
//! A ticker changed without a change to the index (FB to META) isn't in the
//! table, so undoing an addition can name a ticker the list no longer has:
//! [`History::at`] reports each such step, for a person to reconcile.
//! (Wikipedia's text is CC BY-SA; the fixtures in testdata/ are copies.)

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::NaiveDate;

use super::{Header, Http};

/// The two articles' wikitext.
pub const LIST_URL: &str = "https://en.wikipedia.org/w/index.php?title=List_of_S%26P_500_companies&action=raw";
pub const CHANGES_URL: &str = "https://en.wikipedia.org/w/index.php?title=Historical_components_of_the_S%26P_500&action=raw";

/// A member today.
#[derive(Clone, Debug, PartialEq)]
pub struct Constituent {
    pub ticker: String,
    pub name: String,
    pub cik: Option<u64>,
    pub added: Option<NaiveDate>,
}

/// A company joining or leaving.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub ticker: String,
    pub name: String,
}

/// A change, effective `date`: one in, one out, or (a spin-off, a cut)
/// only one of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub date: NaiveDate,
    pub added: Option<Member>,
    pub removed: Option<Member>,
    pub reason: String,
}

/// The members on a day, and the steps back to it that didn't fit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Membership {
    pub members: BTreeSet<String>,
    /// Undoing an addition whose ticker wasn't a member (renamed since), or
    /// a removal whose ticker already was.
    pub misfits: Vec<String>,
}

/// Today's list and its history.
#[derive(Clone, Debug, PartialEq)]
pub struct History {
    pub constituents: Vec<Constituent>,
    /// Newest first.
    pub changes: Vec<Change>,
}

impl History {
    pub fn parse(list: &str, changes: &str) -> Result<History, String> {
        let mut changes = parse_changes(changes)?;
        changes.sort_by(|a, b| b.date.cmp(&a.date));
        Ok(History { constituents: parse_constituents(list)?, changes })
    }

    /// The members at the close of `date`.
    pub fn at(&self, date: NaiveDate) -> Membership {
        let mut m = Membership { members: self.constituents.iter().map(|c| c.ticker.clone()).collect(), misfits: vec![] };
        for c in self.changes.iter().take_while(|c| c.date > date) {
            if let Some(a) = &c.added {
                if !m.members.remove(&a.ticker) { m.misfits.push(format!("{}: {} added, not a member after", c.date, a.ticker)) }
            }
            if let Some(r) = &c.removed {
                if !m.members.insert(r.ticker.clone()) { m.misfits.push(format!("{}: {} removed, a member after", c.date, r.ticker)) }
            }
        }
        m
    }

    /// Everyone removed after `since` (the companies a survivors-only
    /// sample leaves out), newest first.
    pub fn removed_since(&self, since: NaiveDate) -> Vec<(NaiveDate, &Member)> {
        self.changes.iter().take_while(|c| c.date > since).filter_map(|c| c.removed.as_ref().map(|r| (c.date, r))).collect()
    }
}

/// Both articles through `http`, parsed.
pub async fn history(http: Arc<dyn Http>) -> Result<History, String> {
    let headers = vec![Header { name: "User-Agent".into(), value: super::fred::USER_AGENT.into() }];
    let mut texts = Vec::new();
    for url in [LIST_URL, CHANGES_URL] {
        let r = http.get(url.into(), headers.clone()).await.map_err(|e| e.to_string())?;
        if r.status != 200 { return Err(format!("{}: HTTP {}", url, r.status)) }
        texts.push(String::from_utf8(r.body).map_err(|e| e.to_string())?);
    }
    History::parse(&texts[0], &texts[1])
}

/// The rows of the wikitext table with `id`: each row's cells, header rows
/// left out. A cell starts a line with `|` (or `||`), more follow on it
/// after `||`, and a line starting otherwise continues the cell before.
fn table_rows(text: &str, id: &str) -> Result<Vec<Vec<String>>, String> {
    let open = format!("id=\"{}\"", id);
    let start = text.lines().position(|l| l.starts_with("{|") && l.contains(&open)).ok_or_else(|| format!("no table {}", id))?;
    let mut rows = Vec::new();
    let mut cells: Vec<String> = Vec::new();
    let mut header = false;
    for line in text.lines().skip(start + 1) {
        let t = line.trim_end();
        if t.starts_with("|}") || t.trim() == "|-" {
            if !header && !cells.is_empty() { rows.push(std::mem::take(&mut cells)) }
            cells.clear();
            header = false;
            if t.starts_with("|}") { return Ok(rows) }
        } else if t.starts_with('!') {
            header = true;
        } else if let Some(rest) = t.strip_prefix('|') {
            let rest = rest.strip_prefix('|').unwrap_or(rest);
            cells.extend(rest.split("||").map(|c| c.trim().to_string()));
        } else if let Some(last) = cells.last_mut() {
            last.push('\n');
            last.push_str(t);
        }
    }
    Err(format!("table {} not closed", id))
}

/// `[[Target|Shown]]` as Shown, `[[Shown]]` as Shown, references dropped.
fn plain(cell: &str) -> String {
    let mut s = cell.to_string();
    while let Some(i) = s.find("<ref") {
        let end = match (s[i..].find("/>"), s[i..].find("</ref>")) {
            (Some(a), Some(b)) if a < b && !s[i..i + a].contains('>') => i + a + 2,
            (_, Some(b)) => i + b + 6,
            (Some(a), None) => i + a + 2,
            (None, None) => s.len(),
        };
        s.replace_range(i..end, "");
    }
    while let Some(i) = s.find("[[") {
        let Some(j) = s[i..].find("]]").map(|j| i + j) else { break };
        let inner = s[i + 2..j].to_string();
        let shown = inner.rsplit('|').next().unwrap_or(&inner).to_string();
        s.replace_range(i..j + 2, &shown);
    }
    s.trim().to_string()
}

/// A ticker as written: plain, or `{{NyseSymbol|MMM}}`.
fn ticker(cell: &str) -> String {
    let t = cell.trim();
    let t = match (t.strip_prefix("{{"), t.find("}}")) {
        (Some(_), Some(end)) => t[2..end].rsplit('|').next().unwrap_or(""),
        _ => t,
    };
    // A stray cell separator left on it ("ALLE |").
    t.trim_matches(|c: char| c == '|' || c.is_whitespace()).to_uppercase()
}

fn member(ticker_cell: &str, name_cell: &str) -> Option<Member> {
    let t = ticker(ticker_cell);
    (!t.is_empty()).then(|| Member { ticker: t, name: plain(name_cell) })
}

fn date(cell: &str) -> Result<NaiveDate, String> {
    let d = plain(cell);
    NaiveDate::parse_from_str(&d, "%B %d, %Y").or_else(|_| NaiveDate::parse_from_str(&d, "%Y-%m-%d"))
        .map_err(|_| format!("a date {:?}", d))
}

pub fn parse_changes(text: &str) -> Result<Vec<Change>, String> {
    table_rows(text, "changes")?.into_iter().map(|c| {
        if c.len() < 6 { return Err(format!("a change with {} cells: {:?}", c.len(), c)) }
        Ok(Change { date: date(&c[0])?, added: member(&c[1], &c[2]), removed: member(&c[3], &c[4]), reason: plain(&c[5]) })
    }).collect()
}

pub fn parse_constituents(text: &str) -> Result<Vec<Constituent>, String> {
    table_rows(text, "constituents")?.into_iter().map(|c| {
        if c.len() < 7 { return Err(format!("a constituent with {} cells: {:?}", c.len(), c)) }
        Ok(Constituent {
            ticker: ticker(&c[0]),
            name: plain(&c[1]),
            added: date(&c[5]).ok(),
            cik: plain(&c[6]).parse().ok(),
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history() -> History {
        History::parse(include_str!("../../testdata/sp500-list.wiki"), include_str!("../../testdata/sp500-changes.wiki")).unwrap()
    }

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    #[test]
    fn reads_both_tables() {
        let h = history();
        assert_eq!(h.constituents.len(), 503);
        let mmm = &h.constituents[0];
        assert_eq!((mmm.ticker.as_str(), mmm.name.as_str(), mmm.cik, mmm.added), ("MMM", "3M", Some(66740), Some(day(1957, 3, 4))));
        assert!(h.changes.len() > 400);
        let okta = &h.changes[0];
        assert_eq!(okta.date, day(2026, 10, 30));
        assert_eq!(okta.added, Some(Member { ticker: "OKTA".into(), name: "Okta, Inc.".into() }));
        assert_eq!(okta.removed, Some(Member { ticker: "KVUE".into(), name: "Kenvue".into() }));
        assert!(!okta.reason.contains("[["));
        // A cut with no addition; a spin-off with no removal.
        assert!(h.changes.iter().any(|c| c.date == day(2026, 10, 6) && c.added.is_none() && c.removed.as_ref().is_some_and(|r| r.ticker == "CTVA")));
        assert!(h.changes.iter().any(|c| c.date == day(2026, 10, 1) && c.removed.is_none() && c.added.as_ref().is_some_and(|a| a.ticker == "VYLR")));
    }

    #[test]
    fn members_on_a_day_are_today_undone() {
        let h = history();
        let before = h.at(day(2026, 10, 29));
        assert!(before.members.contains("KVUE") && !before.members.contains("OKTA"));
        let after = h.at(day(2026, 10, 30));
        assert!(after.members.contains("OKTA") && !after.members.contains("KVUE"));
        // Back to 2011: still about five hundred, with few misfits to reconcile.
        let then = h.at(day(2011, 1, 3));
        assert!((480..=520).contains(&then.members.len()), "{} members", then.members.len());
        assert!(then.misfits.len() < 60, "{} misfits: {:?}", then.misfits.len(), then.misfits);
    }
}

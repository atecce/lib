//! Reports on companies, written by hand in Markdown (reports/TICKER.md)
//! and compiled in: the apps show one under its company's view. A report
//! comes as blocks the screen lays out itself (headings, paragraphs, lists,
//! tables), the inline marks (bold, links, code) left in each block's text
//! for the screen's own inline Markdown.
//!
//! The Markdown is the plain kind these reports are written in: `#` the
//! title, then the date on a line of its own; `##` and `###` headings;
//! paragraphs; `- ` lists (`- [ ] ` and `- [x] ` as checkboxes); tables of
//! `|` rows, the second row the header's rule.

/// The reports there are, by ticker (or tickers, a pair's: "ANT-INTU").
const REPORTS: &[(&str, &str)] = &[
    ("AAPL", include_str!("../reports/AAPL.md")),
    ("ANT", include_str!("../reports/ANT.md")),
    // A pair: under each of its companies' pages.
    ("ANT-INTU", include_str!("../reports/ANT-INTU.md")),
    ("BRK-B", include_str!("../reports/BRK.md")),
    // Two funds as a baseline: under each.
    ("COVERED-CALLS", include_str!("../reports/COVERED-CALLS.md")),
    ("DUOL", include_str!("../reports/DUOL.md")),
    // Not a company's: the valuation models against trees.
    ("GRADIENT-BOOSTING", include_str!("../reports/GRADIENT-BOOSTING.md")),
    ("HOOD", include_str!("../reports/HOOD.md")),
    ("INTU", include_str!("../reports/INTU.md")),
    // Not a company's: headcount and median pay, under each it names.
    ("LABOR-COSTS", include_str!("../reports/LABOR-COSTS.md")),
    ("LEASES", include_str!("../reports/LEASES.md")),
    // Not a company's: choosing a model for each, in Apple's and Rust's ecosystems.
    ("MACHINE-LEARNING", include_str!("../reports/MACHINE-LEARNING.md")),
    ("NVDA", include_str!("../reports/NVDA.md")),
    // Not a company's: portfolio theory, and baskets against baskets.
    ("PORTFOLIO-THEORY", include_str!("../reports/PORTFOLIO-THEORY.md")),
    // Not a company's: the Funds screen's explainer.
    ("SHARPE-RATIO", include_str!("../reports/SHARPE-RATIO.md")),
    // A thesis: under every company it names.
    ("SOFTWARE-AND-AI", include_str!("../reports/SOFTWARE-AND-AI.md")),
];

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Report {
    pub ticker: String,
    pub title: String,
    /// As written ("2026-12-06").
    pub date: String,
    /// The companies it's about, beyond its own ticker (a pair's, a
    /// thesis's): a "Companies: ANT, INTU" line under the date.
    pub companies: Vec<String>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    List { items: Vec<ListItem> },
    Table { header: Vec<String>, rows: Vec<Vec<String>> },
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ListItem {
    pub text: String,
    /// A checkbox's state; None for a plain item.
    pub checked: Option<bool>,
}

/// `ticker`'s report, if there is one.
#[uniffi::export]
pub fn report(ticker: String) -> Option<Report> {
    let t = ticker.to_uppercase();
    REPORTS.iter().find(|(k, _)| *k == t).map(|(k, md)| parse(k, md))
}

/// The tickers with a report.
#[uniffi::export]
pub fn report_tickers() -> Vec<String> {
    REPORTS.iter().map(|(k, _)| k.to_string()).collect()
}

/// A report's Markdown as blocks.
pub fn parse(ticker: &str, md: &str) -> Report {
    let mut title = String::new();
    let mut date = String::new();
    let mut companies: Vec<String> = Vec::new();
    let mut blocks: Vec<Block> = Vec::new();
    // What's being gathered: a paragraph's lines, a list's items, a table's rows.
    let mut lines: Vec<&str> = Vec::new();
    let mut items: Vec<ListItem> = Vec::new();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let flush = |blocks: &mut Vec<Block>, lines: &mut Vec<&str>, items: &mut Vec<ListItem>, rows: &mut Vec<Vec<String>>| {
        if !lines.is_empty() { blocks.push(Block::Paragraph { text: lines.join(" ") }); lines.clear() }
        if !items.is_empty() { blocks.push(Block::List { items: std::mem::take(items) }) }
        if !rows.is_empty() {
            let mut all = std::mem::take(rows);
            let header = all.remove(0);
            // The header's rule (| --- | --- |).
            if all.first().is_some_and(|r| r.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))) { all.remove(0); }
            blocks.push(Block::Table { header, rows: all });
        }
    };
    for raw in md.lines() {
        let line = raw.trim_end();
        let t = line.trim_start();
        if t.is_empty() {
            flush(&mut blocks, &mut lines, &mut items, &mut rows);
        } else if let Some(h) = t.strip_prefix("# ").filter(|_| title.is_empty()) {
            title = h.trim().to_string();
        } else if date.is_empty() && blocks.is_empty() && lines.is_empty() && !title.is_empty() && looks_like_date(t) {
            date = t.to_string();
        } else if let Some(list) = t.strip_prefix("Companies:").filter(|_| blocks.is_empty() && lines.is_empty() && companies.is_empty()) {
            companies = list.split(',').map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty()).collect();
        } else if let Some((level, h)) = heading(t) {
            flush(&mut blocks, &mut lines, &mut items, &mut rows);
            blocks.push(Block::Heading { level, text: h.to_string() });
        } else if let Some(item) = t.strip_prefix("- ") {
            if !lines.is_empty() || !rows.is_empty() { flush(&mut blocks, &mut lines, &mut items, &mut rows) }
            let (checked, text) = match item.get(..4) {
                Some("[ ] ") => (Some(false), &item[4..]),
                Some("[x] ") | Some("[X] ") => (Some(true), &item[4..]),
                _ => (None, item),
            };
            items.push(ListItem { text: text.trim().to_string(), checked });
        } else if t.starts_with('|') {
            if !lines.is_empty() || !items.is_empty() { flush(&mut blocks, &mut lines, &mut items, &mut rows) }
            let inner = t.trim_matches('|');
            rows.push(inner.split('|').map(|c| c.trim().to_string()).collect());
        } else if let Some(last) = items.last_mut().filter(|_| raw.starts_with("  ")) {
            // A list item's text continued on an indented line.
            last.text.push(' ');
            last.text.push_str(t);
        } else {
            if !items.is_empty() || !rows.is_empty() { flush(&mut blocks, &mut lines, &mut items, &mut rows) }
            lines.push(t);
        }
    }
    flush(&mut blocks, &mut lines, &mut items, &mut rows);
    Report { ticker: ticker.to_string(), title, date, companies, blocks }
}

fn heading(t: &str) -> Option<(u8, &str)> {
    let level = t.bytes().take_while(|b| *b == b'#').count();
    (2..=4).contains(&level).then(|| t[level..].strip_prefix(' ')).flatten().map(|h| (level as u8, h.trim()))
}

fn looks_like_date(t: &str) -> bool {
    t.len() == 10 && t.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_blocks() {
        let r = parse("X", "# Title\n\n2026-12-06\n\nA lead, on\ntwo lines.\n\n## Part\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n- one\n  continued\n- [ ] to do\n- [x] done\n\nAfter.\n");
        assert_eq!((r.title.as_str(), r.date.as_str()), ("Title", "2026-12-06"));
        assert_eq!(r.blocks, vec![
            Block::Paragraph { text: "A lead, on two lines.".into() },
            Block::Heading { level: 2, text: "Part".into() },
            Block::Table { header: vec!["A".into(), "B".into()], rows: vec![vec!["1".into(), "2".into()]] },
            Block::List { items: vec![
                ListItem { text: "one continued".into(), checked: None },
                ListItem { text: "to do".into(), checked: Some(false) },
                ListItem { text: "done".into(), checked: Some(true) },
            ] },
            Block::Paragraph { text: "After.".into() },
        ]);
    }

    #[test]
    fn intuits_report_parses_whole() {
        let r = report("intu".into()).unwrap();
        assert_eq!(r.title, "Intuit after the fall");
        assert_eq!(r.date, "2026-12-06");
        let headings: Vec<&str> = r.blocks.iter().filter_map(|b| match b { Block::Heading { text, .. } => Some(text.as_str()), _ => None }).collect();
        assert_eq!(headings.first(), Some(&"The fall, in four steps"));
        assert_eq!(headings.last(), Some(&"Sources"));
        // Every table's rows as wide as its header.
        for b in &r.blocks {
            if let Block::Table { header, rows } = b {
                assert!(rows.iter().all(|row| row.len() == header.len()), "{:?}", header);
            }
        }
        assert_eq!(report_tickers(), vec!["AAPL", "ANT", "ANT-INTU", "BRK-B", "COVERED-CALLS", "DUOL", "GRADIENT-BOOSTING", "HOOD", "INTU", "LABOR-COSTS", "LEASES", "MACHINE-LEARNING", "NVDA", "PORTFOLIO-THEORY", "SHARPE-RATIO", "SOFTWARE-AND-AI"]);
        assert_eq!(report("ANT-INTU".into()).unwrap().companies, vec!["ANT", "INTU"]);
        assert!(report("SOFTWARE-AND-AI".into()).unwrap().companies.contains(&"OKTA".to_string()));
        // Every report parses with a title, a date and its tables whole.
        for t in report_tickers() {
            let r = report(t.clone()).unwrap();
            assert!(!r.title.is_empty() && r.date.len() == 10, "{}", t);
            for b in &r.blocks {
                if let Block::Table { header, rows } = b { assert!(rows.iter().all(|row| row.len() == header.len()), "{}: {:?}", t, header) }
            }
        }
        assert!(report("MSFT".into()).is_none());
    }
}

//! The companies a text names (a headline, a filing's sentence): the
//! registry before any model, as perl/Mentions.pm reads them, with its
//! table generated from the SEC's list (mentions_table.rs). A company is
//! named by an alias of its name, any case ("Palo Alto", "Zscaler"), or by
//! its ticker as a word in capitals (three letters or more, not a word).

#[path = "mentions_table.rs"]
mod table;

fn alias(a: &str) -> Option<&'static str> {
    table::ALIASES.binary_search_by(|(k, _)| (*k).cmp(a)).ok().map(|i| table::ALIASES[i].1)
}

/// A ticker's company name as the SEC writes it ("Palo Alto Networks Inc").
pub fn name_of(ticker: &str) -> Option<&'static str> {
    table::TICKERS.binary_search_by(|(k, _)| (*k).cmp(ticker)).ok().map(|i| table::TICKERS[i].1)
}

fn word(w: &str) -> bool { table::WORDS.binary_search(&w).is_ok() }

/// The tickers `text` names, in the order it names them, each once.
#[uniffi::export]
pub fn mentions(text: String) -> Vec<String> {
    let lower = text.to_lowercase();
    // Words as Mentions.pm takes them: letters, digits and & . ' -, each
    // with where it starts.
    let is_part = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "&.'-".contains(c);
    let mut words: Vec<(usize, &str)> = Vec::new();
    let mut start = None;
    for (i, c) in lower.char_indices() {
        match (is_part(c), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => { words.push((s, &lower[s..i])); start = None }
            _ => {}
        }
    }
    if let Some(s) = start { words.push((s, &lower[s..])) }
    let mut hits: Vec<(usize, &'static str)> = Vec::new();
    for n in (1..=5).rev() {
        for w in words.windows(n) {
            let joined = w.iter().map(|(_, x)| *x).collect::<Vec<_>>().join(" ");
            let a = joined.strip_suffix("'s").unwrap_or(&joined);
            if let Some(t) = alias(a) { hits.push((w[0].0, t)) }
        }
    }
    // Tickers: a run of 3 to 5 capitals with no letter or digit either side.
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_uppercase() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()) {
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_uppercase() { j += 1 }
            let after = j >= bytes.len() || !bytes[j].is_ascii_alphanumeric();
            let t = &text[i..j];
            if after && (3..=5).contains(&t.len()) && !word(&t.to_lowercase()) {
                if let Some(i) = table::TICKERS.binary_search_by(|(k, _)| (*k).cmp(t)).ok() { hits.push((i_pos(&text, t), table::TICKERS[i].0)) }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    hits.sort_by_key(|(at, _)| *at);
    let mut out: Vec<String> = Vec::new();
    for (_, t) in hits {
        if !out.iter().any(|o| o == t) { out.push(t.to_string()) }
    }
    out
}

/// Where a ticker first appears in the text (bytes), for the order.
fn i_pos(text: &str, t: &str) -> usize { text.find(t).unwrap_or(text.len()) }

/// A company named alongside another, and how often.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Related {
    pub ticker: String,
    pub name: String,
    /// The headlines naming both.
    pub count: u32,
}

/// Banks and brokers, whose names in a headline about an analyst's call
/// ("Wells Fargo tips", "Citi raises its target") are the analyst's, not a
/// related company's.
const ANALYSTS: [&str; 16] = ["BAC", "BCS", "C", "DB", "EVR", "GS", "HSBC", "JEF", "JPM", "MS", "MUFG", "NMR", "PIPR", "RJF", "UBS", "WFC"];

fn analysts_call(title: &str) -> bool {
    let t = title.to_lowercase();
    ["raises", "lifts", "cuts", "lowers", "upgrade", "downgrade", "tips", "initiates", "reiterates", "target", "rating",
     "overweight", "underweight", "outperform", "neutral", "price objective"].iter().any(|w| t.contains(w))
}

/// The companies the headlines in `of`'s feed name besides it, most often
/// first (then by ticker): the press's sense of its peers, partners and
/// rivals. A bank named in an analyst's call isn't counted.
pub fn related(titles: &[String], of: &str) -> Vec<Related> {
    let mut count: std::collections::BTreeMap<String, u32> = Default::default();
    for title in titles {
        let call = analysts_call(title);
        for t in mentions(title.clone()) {
            if t == of || (call && ANALYSTS.contains(&t.as_str())) { continue }
            *count.entry(t).or_default() += 1;
        }
    }
    let mut out: Vec<Related> = count.into_iter()
        .map(|(ticker, count)| Related { name: name_of(&ticker).unwrap_or("").to_string(), ticker, count }).collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then(a.ticker.cmp(&b.ticker)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_headlines() {
        let m = |s: &str| mentions(s.to_string());
        assert_eq!(m("Palo Alto Soars 5%, Zscaler Up 7% as Wells Fargo Tips Cybersecurity"), ["PANW", "ZS", "WFC"]);
        assert_eq!(m("Cloudflare (NET) Outperforms Broader Market"), ["NET"]);
        assert!(m("Citi Raises Its Cloudflare Target to $450").iter().all(|t| t != "TGT"), "a price target isn't Target");
        assert!(m("AI Spending to Accelerate").is_empty(), "AI is a word, not a ticker");
        assert_eq!(name_of("NET"), Some("Cloudflare, Inc."));
    }

    #[test]
    fn related_by_the_headlines() {
        let titles = [
            "Palo Alto Soars 5%, Zscaler Up 7% as Wells Fargo Tips Cybersecurity",
            "DDoS Protection Market: Akamai, Cloudflare, NetScout",
            "Cloudflare and Zscaler lead security software",
        ].map(String::from);
        let r = related(&titles, "NET");
        assert_eq!(r.iter().map(|x| (x.ticker.as_str(), x.count)).collect::<Vec<_>>(),
                   [("ZS", 2), ("AKAM", 1), ("NTCT", 1), ("PANW", 1)], "Wells Fargo's call isn't a relation; Cloudflare isn't its own");
        assert_eq!(r[0].name, "Zscaler, Inc.");
    }
}

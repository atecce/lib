//! A company's news as one list, newest first: Yahoo Finance's headlines
//! about its ticker (an RSS feed, no key; unofficial, so asked only for
//! the owner's tickers of interest and kept to the owner), and its own
//! filings as EDGAR lists them (submissions.json: 8-Ks with what they're
//! about, insiders' Form 4s, its 10-Qs and 10-Ks, holders' 13D/13G
//! stakes). Pure: the replies come from the caller.

use chrono::DateTime;

use super::edgar::Submissions;

/// Yahoo's headlines about a ticker, as RSS.
pub fn yahoo_headlines_url(ticker: &str) -> String {
    format!("https://feeds.finance.yahoo.com/rss/2.0/headline?s={}&region=US&lang=en-US", super::yahoo::symbol(ticker))
}

/// What kind of news.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NewsKind {
    /// A headline from the press.
    Headline,
    /// A filing of the company's, or about it (an insider's, a holder's).
    Filing,
}

/// One piece of news.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct News {
    /// When: published, or accepted by EDGAR; seconds since 1970.
    pub time: i64,
    pub kind: NewsKind,
    pub title: String,
    /// Who: the feed, or the filing's form ("8-K", "4").
    pub source: String,
    pub url: String,
}

fn between<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = s.find(open)? + open.len();
    let end = s[start..].find(close)? + start;
    Some(&s[start..end])
}

/// XML's escapes and CDATA undone.
fn unescape(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix("<![CDATA[").and_then(|s| s.strip_suffix("]]>")).unwrap_or(s);
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'").replace("&amp;", "&")
}

/// A Yahoo RSS reply's headlines, in its order; items without a title, a
/// link or a date left out.
pub fn read_yahoo_headlines(xml: &str) -> Vec<News> {
    xml.split("<item>").skip(1).filter_map(|item| {
        let item = item.split("</item>").next()?;
        let time = DateTime::parse_from_rfc2822(between(item, "<pubDate>", "</pubDate>")?.trim()).ok()?.timestamp();
        Some(News {
            time,
            kind: NewsKind::Headline,
            title: unescape(between(item, "<title>", "</title>")?),
            source: "Yahoo Finance".into(),
            url: unescape(between(item, "<link>", "</link>")?),
        })
    }).collect()
}

/// What an 8-K's items say it's about, in words.
fn eight_k(items: &str) -> String {
    let about: Vec<&str> = items.split(',').filter_map(|i| match i.trim() {
        "1.01" => Some("a material agreement"),
        "1.02" => Some("an agreement ended"),
        "2.01" => Some("an acquisition or disposition completed"),
        "2.02" => Some("results"),
        "2.03" => Some("a financial obligation"),
        "2.05" => Some("exit or disposal costs"),
        "2.06" => Some("an impairment"),
        "3.02" => Some("unregistered sales of equity"),
        "5.02" => Some("officers or directors"),
        "5.03" => Some("its charter or bylaws"),
        "5.07" => Some("a shareholder vote"),
        "7.01" => Some("a disclosure (Regulation FD)"),
        "8.01" => Some("other events"),
        _ => None,
    }).collect();
    if about.is_empty() { "8-K".into() } else { format!("8-K: {}", about.join(", ")) }
}

/// The forms worth a glance, and what each is.
fn title(form: &str, items: &str, description: &str) -> Option<String> {
    Some(match form {
        "8-K" | "8-K/A" => eight_k(items),
        "4" | "4/A" => "Form 4: an insider's trade".into(),
        "10-Q" => "Quarterly report (10-Q)".into(),
        "10-K" => "Annual report (10-K)".into(),
        "SC 13D" | "SC 13D/A" | "SCHEDULE 13D" | "SCHEDULE 13D/A" => "A holder's active stake (13D)".into(),
        "SC 13G" | "SC 13G/A" | "SCHEDULE 13G" | "SCHEDULE 13G/A" => "A holder's passive stake (13G)".into(),
        "144" => "Form 144: an insider's planned sale".into(),
        "DEF 14A" => "Proxy statement".into(),
        "S-8" => "Shares registered for employees (S-8)".into(),
        _ if !description.is_empty() && form.starts_with("8-K") => format!("{form}: {description}"),
        _ => return None,
    })
}

/// A company's filings worth a glance from its submissions.json (the
/// newest page, which EDGAR keeps the last thousand or so in), accepted
/// at or after `since` (seconds since 1970), newest first.
pub fn edgar_news(cik: u64, submissions: &[u8], since: i64) -> Result<Vec<News>, String> {
    let s: Submissions = serde_json::from_slice(submissions).map_err(|e| format!("EDGAR's filing list: {e}"))?;
    let r = &s.filings.recent;
    fn at(v: &[String], i: usize) -> &str { v.get(i).map(String::as_str).unwrap_or("") }
    let mut out = Vec::new();
    for i in 0..r.form.len() {
        let Ok(time) = DateTime::parse_from_rfc3339(at(&r.acceptance_date_time, i)).map(|t| t.timestamp()) else { continue };
        if time < since { continue }
        let Some(title) = title(&r.form[i], at(&r.items, i), at(&r.primary_doc_description, i)) else { continue };
        let accession = r.accession_number[i].replace('-', "");
        let document = at(&r.primary_document, i);
        let url = if document.is_empty() {
            format!("https://www.sec.gov/Archives/edgar/data/{cik}/{accession}/")
        } else {
            format!("https://www.sec.gov/Archives/edgar/data/{cik}/{accession}/{document}")
        };
        out.push(News { time, kind: NewsKind::Filing, title, source: r.form[i].clone(), url });
    }
    out.sort_by(|a, b| b.time.cmp(&a.time));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_yahoos_headlines() {
        let xml = r#"<rss><channel><title>Yahoo</title>
            <item><title>ABC &amp; Co. beats</title><link>https://example.com/a?x=1&amp;y=2</link><pubDate>Fri, 18 Dec 2026 22:21:15 +0000</pubDate></item>
            <item><title><![CDATA[No date]]></title><link>https://example.com/b</link></item>
            </channel></rss>"#;
        let h = read_yahoo_headlines(xml);
        assert_eq!(h.len(), 1, "the undated item is left out");
        assert_eq!((h[0].title.as_str(), h[0].url.as_str(), h[0].time), ("ABC & Co. beats", "https://example.com/a?x=1&y=2", 1797632475));
        assert!(yahoo_headlines_url("brk.b").contains("s=BRK-B"));
    }

    /// An invented filing list: results (8-K 2.02), an insider's trade, a
    /// form not worth a glance, and an 8-K older than `since`.
    #[test]
    fn reads_edgars_filings() {
        let json = br#"{"filings":{"recent":{
            "accessionNumber":["0001-26-000001","0001-26-000002","0001-26-000003","0001-26-000004"],
            "form":["8-K","4","424B2","8-K"],
            "reportDate":["2026-12-18","2026-12-17","",""],
            "filingDate":["2026-12-18","2026-12-17","2026-12-16","2026-01-02"],
            "acceptanceDateTime":["2026-12-18T16:05:12.000Z","2026-12-17T18:00:00.000Z","2026-12-16T12:00:00.000Z","2026-01-02T12:00:00.000Z"],
            "items":["2.02,9.01","","","5.02"],
            "primaryDocument":["abc-8k.htm","xslF345X05/form4.xml","p.htm","old.htm"],
            "primaryDocDescription":["8-K","FORM 4","","8-K"]},"files":[]}}"#;
        let since = DateTime::parse_from_rfc3339("2026-06-01T00:00:00Z").unwrap().timestamp();
        let n = edgar_news(1234, json, since).unwrap();
        assert_eq!(n.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(), ["8-K: results", "Form 4: an insider's trade"]);
        assert_eq!(n[0].url, "https://www.sec.gov/Archives/edgar/data/1234/000126000001/abc-8k.htm");
        assert_eq!(n[1].source, "4");
    }
}

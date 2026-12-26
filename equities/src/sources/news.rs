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
    /// What it says in brief: the feed's description of the story (its
    /// first lines, as the publisher gives them); empty for a filing, or a
    /// feed without one.
    pub summary: String,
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
            summary: between(item, "<description>", "</description>").map(|d| text_of(&unescape(d))).unwrap_or_default(),
        })
    }).collect()
}

/// HTML's text: tags dropped (a script's or a style's contents too), its
/// common entities undone, whitespace collapsed.
fn text_of(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let tag = &rest[open..];
        let lower = tag.get(..8).unwrap_or(tag).to_ascii_lowercase();
        let skip_to = if lower.starts_with("<script") { "</script>" } else if lower.starts_with("<style") { "</style>" } else { ">" };
        let low = tag.to_ascii_lowercase();
        rest = match low.find(skip_to) { Some(i) => &tag[i + skip_to.len()..], None => "" };
        out.push(' ');
    }
    out.push_str(rest);
    let out = numeric_entities(&out).replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"")
        .replace("&apos;", "'").replace("&rsquo;", "’").replace("&lsquo;", "‘").replace("&rdquo;", "”").replace("&ldquo;", "“")
        .replace("&mdash;", "—").replace("&ndash;", "–").replace("&hellip;", "…").replace("&amp;", "&");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Numeric character references undone: "&#8217;", "&#x27;" (one that
/// isn't a character is left as it is).
fn numeric_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let (hex, digits) = match after.strip_prefix(['x', 'X']) { Some(h) => (true, h), None => (false, after) };
        let n = digits.find(';').filter(|&n| n > 0 && n <= 8);
        let c = n.and_then(|n| u32::from_str_radix(&digits[..n], if hex { 16 } else { 10 }).ok()).and_then(char::from_u32);
        match (n, c) {
            (Some(n), Some(c)) => { out.push(c); rest = &digits[n + 1..] }
            _ => { out.push_str("&#"); rest = after }
        }
    }
    out.push_str(rest);
    out
}

/// An article page's text, for reading on the device: its paragraphs
/// (<p>…</p>) of a sentence or more, in order, joined, at most `max_chars`
/// (cut at a sentence's end where one is near). A page without such
/// paragraphs (a video, a paywall's notice) gives what it has, perhaps
/// nothing.
#[uniffi::export]
pub fn article_text(html: String, max_chars: u32) -> String {
    let max = max_chars as usize;
    let low = html.to_ascii_lowercase();
    let mut paragraphs = Vec::new();
    let mut at = 0;
    while let Some(i) = low[at..].find("<p") {
        let start = at + i;
        // "<p>" or "<p class=…>", not "<pre>", "<path>".
        let next = low.as_bytes().get(start + 2).copied().unwrap_or(b' ');
        if next != b'>' && !next.is_ascii_whitespace() { at = start + 2; continue }
        let Some(end) = low[start..].find("</p>").map(|e| start + e) else { break };
        let text = text_of(&html[start..end]);
        // A sentence or more: not a caption, a byline, a button.
        if text.len() >= 60 && text.contains(' ') { paragraphs.push(text) }
        at = end + 4;
    }
    let mut out = String::new();
    for p in paragraphs {
        if !out.is_empty() { out.push_str("\n\n") }
        out.push_str(&p);
        if out.len() >= max { break }
    }
    if out.len() > max {
        let mut cut = max;
        while !out.is_char_boundary(cut) { cut -= 1 }
        let head = &out[..cut];
        // At the last sentence's end (a period before a space, a paragraph's
        // break, or the cut) in its final quarter, if any.
        let bytes = head.as_bytes();
        let end = (cut * 3 / 4..cut).rev()
            .find(|&e| bytes[e] == b'.' && bytes.get(e + 1).is_none_or(|b| b.is_ascii_whitespace()))
            .map(|e| e + 1).unwrap_or(cut);
        out.truncate(end);
    }
    out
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
        out.push(News { time, kind: NewsKind::Filing, title, source: r.form[i].clone(), url, summary: String::new() });
    }
    out.sort_by(|a, b| b.time.cmp(&a.time));
    Ok(out)
}

/// Whether a headline is about the company: its title names it (its
/// name's first word, "Cloudflare" of "Cloudflare, Inc.", any case) or
/// its ticker (as a word, in capitals). Yahoo's feed for a ticker carries
/// its peers' news that only mention it inside.
pub fn about(title: &str, ticker: &str, company: &str) -> bool {
    let name: String = company.split(|c: char| !c.is_alphanumeric()).find(|w| w.len() > 1).unwrap_or("").to_lowercase();
    let lower = title.to_lowercase();
    let names = !name.is_empty() && lower.split(|c: char| !c.is_alphanumeric()).any(|w| w == name);
    let ticker = super::yahoo::symbol(ticker);
    names || title.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).any(|w| w == ticker)
}

/// A Form 4's own XML, from its filing list's primary document (the
/// rendered page, "xslF345X05/form4.xml", is the XML styled).
pub fn form4_xml_url(news_url: &str) -> String {
    match news_url.rsplit_once('/') {
        Some((dir, file)) => {
            let dir = dir.rsplit_once('/').filter(|(_, last)| last.starts_with("xsl")).map(|(d, _)| d).unwrap_or(dir);
            format!("{dir}/{file}")
        }
        None => news_url.to_string(),
    }
}

/// "SEIFERT THOMAS J" as "Thomas J Seifert": EDGAR writes the last name first.
fn person(name: &str) -> String {
    let words: Vec<String> = name.split_whitespace().map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default()
    }).collect();
    match words.split_first() {
        Some((last, rest)) if !rest.is_empty() && name == name.to_uppercase() => format!("{} {}", rest.join(" "), last),
        _ => words.join(" "),
    }
}

/// A Form 4's trades as a line: who (and their role), then each kind of
/// trade in common stock, the open market's first ("sold 10,000 shares at
/// $343.54"), awards, exercises and shares withheld for taxes after; None
/// if it reads no owner.
pub fn read_form4(xml: &str) -> Option<String> {
    let value = |s: &str, tag: &str| between(s, &format!("<{tag}>"), &format!("</{tag}>")).map(|v| unescape(between(v, "<value>", "</value>").unwrap_or(v)));
    let owner = person(&value(xml, "rptOwnerName")?);
    let role = if value(xml, "isOfficer").as_deref() == Some("1") {
        value(xml, "officerTitle").unwrap_or_else(|| "officer".into())
    } else if value(xml, "isDirector").as_deref() == Some("1") {
        "director".into()
    } else if value(xml, "isTenPercentOwner").as_deref() == Some("1") {
        "10% owner".into()
    } else { String::new() };
    // By code: (shares, dollars).
    let mut by: Vec<(String, f64, f64)> = Vec::new();
    for t in xml.split("<nonDerivativeTransaction>").skip(1) {
        let t = t.split("</nonDerivativeTransaction>").next().unwrap_or("");
        let Some(code) = value(t, "transactionCode") else { continue };
        let shares: f64 = value(t, "transactionShares").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let price: f64 = value(t, "transactionPricePerShare").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        match by.iter_mut().find(|(c, ..)| *c == code) {
            Some(e) => { e.1 += shares; e.2 += shares * price }
            None => by.push((code, shares, shares * price)),
        }
    }
    let n = |v: f64| { let s = format!("{:.0}", v); let mut out = String::new(); for (i, ch) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { out.push(',') } out.push(ch) } out };
    let order = ["P", "S", "A", "M", "F", "G"];
    by.sort_by_key(|(c, ..)| order.iter().position(|o| o == c).unwrap_or(order.len()));
    let parts: Vec<String> = by.iter().filter(|(_, s, _)| *s > 0.0).map(|(code, shares, dollars)| {
        let at = if *dollars > 0.0 { format!(" at ${:.2}", dollars / shares) } else { String::new() };
        match code.as_str() {
            "P" => format!("bought {} shares{at}", n(*shares)),
            "S" => format!("sold {} shares{at}", n(*shares)),
            "A" => format!("awarded {} shares", n(*shares)),
            "M" => format!("exercised options for {} shares", n(*shares)),
            "F" => format!("{} shares withheld for taxes", n(*shares)),
            "G" => format!("gave {} shares", n(*shares)),
            other => format!("{} shares (code {other})", n(*shares)),
        }
    }).collect();
    let who = if role.is_empty() { owner } else { format!("{owner}, {role}") };
    Some(if parts.is_empty() { format!("Form 4: {who}") } else { format!("Form 4: {who}: {}", parts.join("; ")) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headlines_about_the_company() {
        assert!(about("What Did Cloudflare Tell You Before Its Stock Ran?", "NET", "Cloudflare, Inc."));
        assert!(about("NET jumps after earnings", "NET", "Cloudflare, Inc."));
        assert!(!about("Palo Alto Soars 5%, Zscaler Up 7%", "NET", "Cloudflare, Inc."));
        assert!(!about("Net income rises at peers", "NET", "Cloudflare, Inc."), "the word in lower case isn't the ticker");
        assert!(about("NVIDIA's next chip", "NVDA", "NVIDIA CORP"));
    }

    /// An invented Form 4: an officer's open-market sale in two lots and
    /// shares withheld for taxes, the sale first.
    #[test]
    fn reads_a_form_4() {
        let xml = r#"<ownershipDocument><reportingOwner><reportingOwnerId><rptOwnerName>DOE JANE Q</rptOwnerName></reportingOwnerId>
            <reportingOwnerRelationship><isDirector>0</isDirector><isOfficer>1</isOfficer><officerTitle>Chief Financial Officer</officerTitle></reportingOwnerRelationship></reportingOwner>
            <nonDerivativeTable>
            <nonDerivativeTransaction><transactionCoding><transactionCode>F</transactionCode></transactionCoding>
              <transactionAmounts><transactionShares><value>2943</value></transactionShares><transactionPricePerShare><value>343.54</value></transactionPricePerShare></transactionAmounts></nonDerivativeTransaction>
            <nonDerivativeTransaction><transactionCoding><transactionCode>S</transactionCode></transactionCoding>
              <transactionAmounts><transactionShares><value>6000</value></transactionShares><transactionPricePerShare><value>340</value></transactionPricePerShare></transactionAmounts></nonDerivativeTransaction>
            <nonDerivativeTransaction><transactionCoding><transactionCode>S</transactionCode></transactionCoding>
              <transactionAmounts><transactionShares><value>4000</value></transactionShares><transactionPricePerShare><value>345</value></transactionPricePerShare></transactionAmounts></nonDerivativeTransaction>
            </nonDerivativeTable></ownershipDocument>"#;
        assert_eq!(read_form4(xml).unwrap(), "Form 4: Jane Q Doe, Chief Financial Officer: sold 10,000 shares at $342.00; 2,943 shares withheld for taxes");
        assert_eq!(form4_xml_url("https://www.sec.gov/Archives/edgar/data/1/0001/xslF345X05/form4.xml"), "https://www.sec.gov/Archives/edgar/data/1/0001/form4.xml");
        assert_eq!(form4_xml_url("https://www.sec.gov/Archives/edgar/data/1/0001/wk-form4.xml"), "https://www.sec.gov/Archives/edgar/data/1/0001/wk-form4.xml");
    }

    #[test]
    fn reads_yahoos_headlines() {
        let xml = r#"<rss><channel><title>Yahoo</title>
            <item><title>ABC &amp; Co. beats</title><link>https://example.com/a?x=1&amp;y=2</link><description>&lt;p&gt;Sales rose &amp;amp; margins held.&lt;/p&gt;</description><pubDate>Fri, 18 Dec 2026 22:21:15 +0000</pubDate></item>
            <item><title><![CDATA[No date]]></title><link>https://example.com/b</link></item>
            </channel></rss>"#;
        let h = read_yahoo_headlines(xml);
        assert_eq!(h.len(), 1, "the undated item is left out");
        assert_eq!((h[0].title.as_str(), h[0].url.as_str(), h[0].time), ("ABC & Co. beats", "https://example.com/a?x=1&y=2", 1797632475));
        assert_eq!(h[0].summary, "Sales rose & margins held.");
        assert!(yahoo_headlines_url("brk.b").contains("s=BRK-B"));
    }

    /// An invented article page: its paragraphs of a sentence or more, in
    /// order, without the script, the caption, the <pre>; cut near a
    /// sentence's end.
    #[test]
    fn reads_an_articles_paragraphs() {
        let html = r#"<html><head><script>var p = "<p>not this</p>";</script><style>p { color: red }</style></head><body>
            <p class="caption">Photo: Reuters</p>
            <p>ABC&#8217;s revenue rose 12% in the quarter, the company said on Thursday, beating what analysts expected.</p>
            <pre>code</pre>
            <p>Its chief executive said demand for <a href="/x">its chips</a> would stay strong through next year, citing new orders.</p>
            </body></html>"#;
        let text = article_text(html.into(), 10_000);
        assert_eq!(text, "ABC’s revenue rose 12% in the quarter, the company said on Thursday, beating what analysts expected.\n\n\
                          Its chief executive said demand for its chips would stay strong through next year, citing new orders.");
        let short = article_text(html.into(), 120);
        assert!(short.len() <= 120 && short.ends_with("expected."), "{short}");
        assert_eq!(article_text("<div>no paragraphs</div>".into(), 100), "");
        assert_eq!(text_of("SpaceX&#x27;s &#8220;Starship&#8221; &amp; Nvidia&rsquo;s &#xZZ; &#99999999999;"),
                   "SpaceX's “Starship” & Nvidia’s &#xZZ; &#99999999999;");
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

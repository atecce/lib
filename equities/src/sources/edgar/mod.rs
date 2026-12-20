//! SEC EDGAR, as pure logic: where a company's filings are listed and what
//! pages a filing has (the URLs), and reading each into equities' items:
//! the ticker map, a company's filing list (submissions), a filing's
//! `FilingSummary.xml`, and its statement pages (`filing`, `sheet_info`, and
//! the older Financial_Report.xlsx, `xlsx`). Fetching is the caller's,
//! through the pages handed to `filing::reader`: the server's from its disk
//! cache (atecce/optimates' data/edgar), the apps' through `Http`.

use chrono::NaiveDate;
use serde::Deserialize;

/// Reading a filing's statements: the rendered pages (filing), their
/// tables' headers (sheet_info), and the older Financial_Report.xlsx (xlsx),
/// into equities' items: `filing::EdgarFiling` implements
/// `equities::statements::Statements`.
pub mod elements;
pub mod labels;
pub mod filing;
pub mod sheet_info;
/// An issuer brought up to date from EDGAR, through `Http` into a `Store`.
pub mod sync;
pub mod xlsx;
/// The calamine the workbook reader uses, for tools reading its cells.
pub use calamine;

/// The reports kept: foreign filers (TSMC) file annual 20-Fs instead of
/// 10-Ks, and no 10-Qs.
pub const FORMS: [&str; 3] = ["10-Q", "10-K", "20-F"];

/// The SEC's map of tickers to CIKs.
pub const TICKERS_URL: &str = "https://www.sec.gov/files/company_tickers.json";

/// A company's filing list, the newest (later pages are named in it).
pub fn submissions_url(cik: u64) -> String {
    format!("https://data.sec.gov/submissions/CIK{:010}.json", cik)
}

/// An older page of a company's filing list, by the name the list gives it.
pub fn submissions_page_url(name: &str) -> String {
    format!("https://data.sec.gov/submissions/{}", name)
}

/// A file of a filing: its `FilingSummary.xml`, or a page it lists (R2.htm).
pub fn filing_file_url(f: &Filing, file: &str) -> String {
    format!("https://www.sec.gov/Archives/edgar/data/{}/{}/{}", f.cik, f.accession_dir(), file)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Filing {
    pub cik: u64,
    /// e.g. "0001564590-20-047486"
    pub accession: String,
    pub form: String,
    pub report_date: NaiveDate,
    pub filing_date: NaiveDate,
    /// The filing's main document ("aapl-20250927.htm"): the 10-K's text, the
    /// proxy statement. Empty where EDGAR doesn't say.
    pub primary_document: String,
}

impl Filing {
    /// The accession as EDGAR's archive names its folder: digits only.
    pub fn accession_dir(&self) -> String {
        self.accession.replace('-', "")
    }
}

#[derive(Debug)]
pub enum EdgarError {
    /// The filing predates EDGAR's rendered HTML statement pages: it has no
    /// `FilingSummary.xml`, or one listing only the older `R*.xml` renderings.
    NoFilingSummary,
    TickerNotFound(String),
    /// Not in the cache: run `fetch` first.
    NotFetched(std::path::PathBuf),
}

impl std::fmt::Display for EdgarError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EdgarError::NoFilingSummary => write!(f, "no rendered HTML statements"),
            EdgarError::TickerNotFound(t) => write!(f, "ticker {} not found", t),
            EdgarError::NotFetched(p) => write!(f, "not fetched yet: {}", p.display()),
        }
    }
}

impl std::error::Error for EdgarError {}

/// One page listed in `FilingSummary.xml`.
#[derive(Debug, Clone)]
pub struct Report {
    pub file: String,
    pub short_name: String,
    /// "Cover", "Statements", "Details", "Notes", ...; absent in older summaries.
    pub category: Option<String>,
    /// EDGAR's own classification, from the long name ("1003000 - Statement -
    /// Consolidated Balance Sheets"): "Document" (the cover), "Statement" or
    /// "Disclosure" (the notes).
    pub kind: Option<String>,
}

/// The pages listed in `FilingSummary.xml`, in filing order (cover page, then
/// statements, then notes).
pub fn parse_filing_summary(xml: &str) -> Vec<Report> {
    let mut reports = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<Report ").or_else(|| rest.find("<Report>")) {
        let Some(len) = rest[start..].find("</Report>") else { break };
        let block = &rest[start..start + len];
        if let Some(file) = tag(block, "HtmlFileName") {
            reports.push(Report {
                file,
                short_name: tag(block, "ShortName").unwrap_or_default(),
                category: tag(block, "MenuCategory"),
                kind: tag(block, "LongName").and_then(|n| Some(n.split(" - ").nth(1)?.trim().to_string())),
            });
        }
        rest = &rest[start + len..];
    }
    reports
}

fn tag(block: &str, name: &str) -> Option<String> {
    let open = format!("<{}>", name);
    let close = format!("</{}>", name);
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&close)? + start;
    Some(block[start..end].trim().to_string())
}

/// The pages kept from a filing: its cover and statements, by EDGAR's
/// classification of each page (`Report::kind`), wherever it is listed: some
/// filers list statements after their notes. Without one, by category (early
/// 2022 summaries put some statements under "Uncategorized"); without either,
/// every page.
pub fn statement_pages(reports: &[Report]) -> Vec<&Report> {
    const NOTES: [&str; 4] = ["Notes", "Details", "Policies", "Tables"];
    reports.iter()
        .filter(|r| match (&r.kind, &r.category) {
            (Some(kind), _) => kind == "Document" || kind == "Statement",
            (None, Some(c)) => !NOTES.contains(&c.as_str()),
            (None, None) => true,
        })
        .collect()
}

/// One entry of the SEC's ticker map.
#[derive(Deserialize)]
pub struct TickerEntry {
    pub cik_str: u64,
    pub ticker: String,
}

/// The SEC's ticker map, as `company_tickers.json` has it.
pub type TickerMap = std::collections::HashMap<String, TickerEntry>;

/// "CIK1018724" or "CIK0001018724" (any case): the number.
pub fn parse_cik(s: &str) -> Option<u64> {
    let digits = s.get(..3).filter(|p| p.eq_ignore_ascii_case("CIK")).map(|_| &s[3..])?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The CIK for `ticker`. Class shares are "BF.B" in most lists, "BF-B" at the
/// SEC. A company listed only by its classes (Berkshire Hathaway: BRK-A,
/// BRK-B) is found by the bare symbol, "BRK", when all classes share one CIK.
pub fn find_cik(map: &TickerMap, ticker: &str) -> Option<u64> {
    let want = ticker.replace('.', "-");
    if let Some(e) = map.values().find(|e| e.ticker.replace('.', "-").eq_ignore_ascii_case(&want)) {
        return Some(e.cik_str);
    }
    let prefix = format!("{}-", want.to_uppercase());
    let mut ciks = map.values().filter(|e| e.ticker.to_uppercase().starts_with(&prefix)).map(|e| e.cik_str);
    let first = ciks.next()?;
    ciks.all(|c| c == first).then_some(first)
}

/// A company as its EDGAR filing list describes it.
#[derive(Clone, Debug, Deserialize)]
pub struct Company {
    /// "Apple Inc."
    pub name: String,
    #[serde(default)]
    pub tickers: Vec<String>,
    /// "Nasdaq", "NYSE", one per ticker.
    #[serde(default)]
    pub exchanges: Vec<Option<String>>,
    /// Its industry: the SEC's Standard Industrial Classification.
    #[serde(default)]
    pub sic: Option<String>,
}

/// A company's filing list, `submissions.json`.
#[derive(Deserialize)]
pub struct Submissions {
    pub filings: SubmissionFilings,
}

#[derive(Deserialize)]
pub struct SubmissionFilings {
    pub recent: FilingColumns,
    #[serde(default)]
    pub files: Vec<SubmissionFile>,
}

/// An older page of the filing list.
#[derive(Deserialize)]
pub struct SubmissionFile {
    pub name: String,
    /// How many filings the page holds, to tell a stale copy of it.
    #[serde(rename = "filingCount")]
    pub filing_count: usize,
}

/// EDGAR lists filings column-wise: the i-th entry of each vector is filing i.
#[derive(Deserialize)]
pub struct FilingColumns {
    #[serde(rename = "accessionNumber")]
    pub accession_number: Vec<String>,
    pub form: Vec<String>,
    #[serde(rename = "reportDate")]
    pub report_date: Vec<String>,
    #[serde(rename = "filingDate")]
    pub filing_date: Vec<String>,
    #[serde(rename = "primaryDocument", default)]
    pub primary_document: Vec<String>,
    /// When EDGAR accepted it ("2026-12-18T16:05:12.000Z"): a filing's
    /// moment, for the news (sources::news).
    #[serde(rename = "acceptanceDateTime", default)]
    pub acceptance_date_time: Vec<String>,
    /// An 8-K's items ("2.02,9.01").
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(rename = "primaryDocDescription", default)]
    pub primary_doc_description: Vec<String>,
}

/// The given forms among a company's filings, oldest first: EDGAR lists
/// them in pages, newest first.
pub fn filings_of(cik: u64, pages: Vec<FilingColumns>, forms: &[&str]) -> Vec<Filing> {
    let mut filings = Vec::new();
    for page in pages {
        for i in 0..page.form.len() {
            if !forms.contains(&page.form[i].as_str()) {
                continue;
            }
            let (Ok(report_date), Ok(filing_date)) = (
                NaiveDate::parse_from_str(&page.report_date[i], "%Y-%m-%d"),
                NaiveDate::parse_from_str(&page.filing_date[i], "%Y-%m-%d"),
            ) else {
                continue;
            };
            filings.push(Filing {
                cik,
                accession: page.accession_number[i].clone(),
                form: page.form[i].clone(),
                report_date,
                filing_date,
                primary_document: page.primary_document.get(i).cloned().unwrap_or_default(),
            });
        }
    }
    filings.sort_by_key(|f| (f.filing_date, f.accession.clone()));
    filings.dedup_by(|a, b| a.accession == b.accession);
    filings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ciks() {
        assert_eq!(parse_cik("CIK1018724"), Some(1018724));
        assert_eq!(parse_cik("cik0001018724"), Some(1018724));
        assert_eq!(parse_cik("CIEN"), None);
        assert_eq!(parse_cik("CIK"), None);
    }

    #[test]
    fn urls() {
        assert_eq!(submissions_url(320193), "https://data.sec.gov/submissions/CIK0000320193.json");
        let f = Filing { cik: 320193, accession: "0000320193-25-000079".into(), form: "10-K".into(),
                         report_date: NaiveDate::from_ymd_opt(2025, 9, 27).unwrap(), filing_date: NaiveDate::from_ymd_opt(2025, 10, 31).unwrap(),
                         primary_document: "aapl-20250927.htm".into() };
        assert_eq!(filing_file_url(&f, "R2.htm"), "https://www.sec.gov/Archives/edgar/data/320193/000032019325000079/R2.htm");
    }

    fn report(short_name: &str, category: Option<&str>, kind: Option<&str>) -> Report {
        Report { file: String::new(), short_name: short_name.into(), category: category.map(Into::into), kind: kind.map(Into::into) }
    }

    #[test]
    fn statement_pages_by_kind_then_category() {
        let reports = [
            report("Document and Entity Information", None, Some("Document")),
            report("Statement of Financial Condition", None, Some("Statement")),
            report("Organization", None, Some("Disclosure")),
            report("Organization (Details)", None, Some("Disclosure")),
            // Listed after the notes.
            report("Consolidated Statements of Operations", None, Some("Statement")),
            report("Audit Information", Some("Notes"), None),
            report("Consolidated Balance Sheets", Some("Uncategorized"), None),
            report("Leases (Details)", Some("Details"), None),
        ];
        let kept: Vec<_> = statement_pages(&reports).iter().map(|r| r.short_name.as_str()).collect();
        assert_eq!(kept, ["Document and Entity Information", "Statement of Financial Condition",
            "Consolidated Statements of Operations", "Consolidated Balance Sheets"]);
    }

    #[test]
    fn class_shares() {
        let map: TickerMap = serde_json::from_str(r#"{
            "0": {"cik_str": 1067983, "ticker": "BRK-B", "title": "BERKSHIRE HATHAWAY INC"},
            "1": {"cik_str": 1067983, "ticker": "BRK-A", "title": "BERKSHIRE HATHAWAY INC"},
            "2": {"cik_str": 14693, "ticker": "BF-B", "title": "BROWN FORMAN CORP"}
        }"#).unwrap();
        assert_eq!(find_cik(&map, "BRK"), Some(1067983));
        assert_eq!(find_cik(&map, "brk.b"), Some(1067983));
        assert_eq!(find_cik(&map, "BF.B"), Some(14693));
        assert_eq!(find_cik(&map, "BF"), Some(14693));
        assert_eq!(find_cik(&map, "XYZQ"), None);
    }
}

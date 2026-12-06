//! MOPS (公開資訊觀測站, Gōngkāi Zīxùn Guāncè Zhàn, "public information
//! observation station"), Taiwan's register of listed companies' filings:
//! each company's quarterly financial report, one page per company and
//! quarter, Big5-encoded HTML from MOPS's XBRL viewer (`t164sb01`):
//! consolidated statements (REPORT_ID C), or a company's own where it has no
//! subsidiaries (A). Reports exist from 2013 Q1, when listed companies began
//! filing IFRS statements in XBRL; the fourth quarter's is the annual one.
//! Where they are and how to read them (`report`); fetching is the caller's
//! (atecce/optimates' data/mops caches them for the server).

pub mod names;
pub mod report;
pub mod sync;

/// The first year with reports: IFRS in XBRL, from 2013.
pub const FIRST_YEAR: i32 = 2013;

const VIEWER: &str = "https://mopsov.twse.com.tw/server-java/t164sb01";

/// A report's page: `report_id` "C" (consolidated) or "A" (the company's
/// own).
pub fn report_url(code: &str, year: i32, quarter: u32, report_id: &str) -> String {
    format!("{}?step=1&CO_ID={}&SYEAR={}&SSEASON={}&REPORT_ID={}", VIEWER, code, year, quarter, report_id)
}

/// Whether a page MOPS served holds statements: MOPS answers a quarter it
/// lacks with a short page, not an error, so a page counts when it's long and
/// names the statement of comprehensive income (綜合損益表, in Big5).
pub fn has_statements(bytes: &[u8]) -> bool {
    const INCOME_STATEMENT_BIG5: &[u8] = &[0xba, 0xee, 0xa6, 0x58, 0xb7, 0x6c, 0xaf, 0x71, 0xaa, 0xed];
    bytes.len() > 20_000 && bytes.windows(INCOME_STATEMENT_BIG5.len()).any(|w| w == INCOME_STATEMENT_BIG5)
}

/// The last day of a quarter (Taiwanese companies all report on the
/// calendar year).
pub fn quarter_end(year: i32, quarter: u32) -> chrono::NaiveDate {
    let (m, d) = match quarter { 1 => (3, 31), 2 => (6, 30), 3 => (9, 30), _ => (12, 31) };
    chrono::NaiveDate::from_ymd_opt(year, m, d).unwrap()
}

/// When a quarter's report was due: 45 days after the quarter (Q1: May 15;
/// Q2: August 14; Q3: November 14), the annual one by March 31. MOPS's page
/// doesn't say when a report was filed, so this stands in for it, as the
/// date the market had it by.
pub fn due(year: i32, quarter: u32) -> chrono::NaiveDate {
    use chrono::NaiveDate;
    match quarter {
        1 => NaiveDate::from_ymd_opt(year, 5, 15),
        2 => NaiveDate::from_ymd_opt(year, 8, 14),
        3 => NaiveDate::from_ymd_opt(year, 11, 14),
        _ => NaiveDate::from_ymd_opt(year + 1, 3, 31),
    }.unwrap()
}

/// A report's identifier, standing in for an accession number:
/// "MOPS-2330-2025Q2".
pub fn id(code: &str, year: i32, quarter: u32) -> String {
    format!("MOPS-{}-{}Q{}", code, year, quarter)
}

/// The MOPS company code for a ticker: "2330.TW" or "2330" is "2330".
pub fn code(ticker: &str) -> String {
    ticker.trim().trim_end_matches(".TW").trim_end_matches(".tw").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_dates_and_urls() {
        assert_eq!(code("2330.TW"), "2330");
        assert_eq!(quarter_end(2025, 2), chrono::NaiveDate::from_ymd_opt(2025, 6, 30).unwrap());
        assert_eq!(due(2025, 4), chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap());
        assert_eq!(id("2330", 2025, 2), "MOPS-2330-2025Q2");
        assert!(report_url("2330", 2025, 2, "C").ends_with("CO_ID=2330&SYEAR=2025&SSEASON=2&REPORT_ID=C"));
        assert!(!has_statements(b"short"));
    }
}

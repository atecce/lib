//! EDINET (Electronic Disclosure for Investors' NETwork), Japan's register
//! of filings, run by the Financial Services Agency: what it lists each day
//! (`Document`), which of those are reports, where their facts are (the API's
//! URLs), and how to read them (`report`: the XBRL facts as CSV, inside a
//! zip). Fetching is the caller's, with its own API key (the subscription key
//! goes in the request; atecce/optimates' data/edinet caches for the server).

use std::io::Read;

use chrono::NaiveDate;
use serde::Deserialize;

pub mod elements;
pub mod labels;
pub mod report;
pub mod sync;

const API: &str = "https://api.edinet-fsa.go.jp/api/v2";

/// The reports kept: annual, quarterly and semiannual, and their amendments.
pub const DOC_TYPES: [&str; 6] = ["120", "130", "140", "150", "160", "170"];

/// The list of what was filed on `date` (with `type=2`, each document's
/// metadata), less the subscription key the caller adds.
pub fn day_list_url(date: NaiveDate) -> String {
    format!("{}/documents.json?date={}&type=2", API, date)
}

/// A document's XBRL facts as CSV, zipped (`type=5`), less the key.
pub fn document_csv_url(doc_id: &str) -> String {
    format!("{}/documents/{}?type=5", API, doc_id)
}

/// A document as EDINET lists it.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Document {
    #[serde(rename = "docID")]
    pub doc_id: String,
    /// The filer's EDINET code, e.g. "E02144" (Toyota).
    #[serde(rename = "edinetCode")]
    pub edinet_code: Option<String>,
    /// The securities code with its check digit, e.g. "72030" for 7203.
    #[serde(rename = "secCode")]
    pub sec_code: Option<String>,
    /// e.g. "トヨタ自動車株式会社" (Toyota Jidōsha Kabushiki-gaisha).
    #[serde(rename = "filerName")]
    pub filer_name: Option<String>,
    #[serde(rename = "docTypeCode")]
    pub doc_type: Option<String>,
    #[serde(rename = "periodStart")]
    pub period_start: Option<NaiveDate>,
    #[serde(rename = "periodEnd")]
    pub period_end: Option<NaiveDate>,
    /// "2025-06-18 09:00", Japan time.
    #[serde(rename = "submitDateTime")]
    pub submitted: Option<String>,
    /// e.g. "有価証券報告書－第121期(2024/04/01－2025/03/31)", the 121st term.
    #[serde(rename = "docDescription")]
    pub description: Option<String>,
    /// "1" when the XBRL facts are available as CSV.
    #[serde(rename = "csvFlag")]
    pub csv_flag: Option<String>,
    /// "1" when withdrawn (取下げ, torisage).
    #[serde(rename = "withdrawalStatus")]
    pub withdrawal: Option<String>,
}

impl Document {
    /// A report kept: annual, quarterly or semiannual, with its facts as CSV,
    /// not withdrawn.
    pub fn is_report(&self) -> bool {
        self.doc_type.as_deref().is_some_and(|t| DOC_TYPES.contains(&t))
            && self.csv_flag.as_deref() == Some("1")
            && self.withdrawal.as_deref() != Some("1")
            && self.edinet_code.is_some()
    }
}

/// A day's list as the API returns it: its documents.
#[derive(Deserialize)]
pub struct DayList {
    #[serde(default)]
    pub results: Vec<Document>,
}

/// The securities code EDINET lists for a Tokyo ticker: "7203.T" or "7203"
/// is "72030" (the code and a check digit, always 0 in these lists); newer
/// alphanumeric codes ("130A") likewise.
pub fn sec_code(ticker: &str) -> String {
    let code = ticker.trim().trim_end_matches(".T").trim_end_matches(".t").to_uppercase();
    if code.len() == 4 { format!("{}0", code) } else { code }
}

/// The Tokyo ticker for a securities code: "72030" is "7203.T".
pub fn ticker(sec_code: &str) -> String {
    let code = sec_code.trim();
    let code = if code.len() == 5 && code.ends_with('0') { &code[..4] } else { code };
    format!("{}.T", code)
}

/// A document's CSV files, each (name, a reader of it), from the zip the
/// API serves (`document_csv_url`): what `report::EdinetReport` reads. The
/// zip came whole off the network (`HttpReply`), and an entry's reader
/// borrows the archive, so each CSV is decompressed into memory here; the
/// server's, from its cache, stream from disk.
pub fn csv_files(zip: &[u8]) -> Result<Vec<(String, Box<dyn Read>)>, Box<dyn std::error::Error>> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip))?;
    let mut files: Vec<(String, Box<dyn Read>)> = Vec::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        if !f.name().ends_with(".csv") { continue }
        let name = f.name().rsplit('/').next().unwrap_or("").to_string();
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)?;
        files.push((name, Box::new(std::io::Cursor::new(bytes))));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_urls() {
        assert_eq!(sec_code("7203.T"), "72030");
        assert_eq!(sec_code("130a"), "130A0");
        assert_eq!(ticker("72030"), "7203.T");
        assert_eq!(document_csv_url("S100ABCD"), "https://api.edinet-fsa.go.jp/api/v2/documents/S100ABCD?type=5");
        let list: DayList = serde_json::from_str(r#"{"results": [{"docID": "S1", "edinetCode": "E02144", "docTypeCode": "120", "csvFlag": "1"}]}"#).unwrap();
        assert!(list.results[0].is_report());
    }
}

//! Listed companies' names, from the Taiwan Stock Exchange's open data
//! (`t187ap03_L`, each listed company's basic facts, no key): its code, its
//! name in full (臺灣積體電路製造股份有限公司), its short name (台積電) and its
//! English short name (TSMC). MOPS's reports carry none an English reader
//! would know them by. Fetching is the caller's.

use std::collections::BTreeMap;

/// The open data's address.
pub const URL: &str = "https://openapi.twse.com.tw/v1/opendata/t187ap03_L";

/// A company's names.
#[derive(Clone, Debug, PartialEq)]
pub struct Names {
    pub code: String,
    pub full: String,
    pub short: String,
    pub english: String,
}

impl Names {
    /// As shown: "TSMC (台積電)", or whichever of the two it has, or the
    /// full name.
    pub fn display(&self) -> String {
        match (self.english.is_empty(), self.short.is_empty()) {
            (false, false) => format!("{} ({})", self.english, self.short),
            (false, true) => self.english.clone(),
            (true, false) => self.short.clone(),
            (true, true) => self.full.clone(),
        }
    }
}

/// Every company in the open data's JSON, by code ("2330").
pub fn parse(json: &str) -> Result<BTreeMap<String, Names>, String> {
    let rows: Vec<BTreeMap<String, serde_json::Value>> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let field = |r: &BTreeMap<String, serde_json::Value>, k: &str| r.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    Ok(rows.iter().filter_map(|r| {
        let code = field(r, "公司代號");
        (!code.is_empty()).then(|| (code.clone(), Names { code, full: field(r, "公司名稱"), short: field(r, "公司簡稱"), english: field(r, "英文簡稱") }))
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_open_data() {
        let names = parse(include_str!("../../../testdata/twse-listed.json")).unwrap();
        assert_eq!(names.len(), 5);
        let tsmc = &names["2330"];
        assert_eq!((tsmc.english.as_str(), tsmc.short.as_str()), ("TSMC", "台積電"));
        assert_eq!(tsmc.display(), "TSMC (台積電)");
        assert_eq!(names["2317"].display(), "HON HAI (鴻海)");
    }

    #[test]
    fn shows_what_it_has() {
        let n = |e: &str, s: &str| Names { code: "1".into(), full: "全名".into(), short: s.into(), english: e.into() };
        assert_eq!(n("", "台泥").display(), "台泥");
        assert_eq!(n("TCC", "").display(), "TCC");
        assert_eq!(n("", "").display(), "全名");
    }
}

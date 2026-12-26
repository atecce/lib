//! eia861_utility DIR NAME-REGEX: a utility's rows in an EIA-861 year
//! (DIR: the unzipped f861YYYY): its sales to ultimate customers by class
//! (revenue, MWh, customers; each part and service type: bundled, delivery
//! only, energy only), its operational data and its reliability.
use calamine::{open_workbook_auto, Data, Reader};

fn rows_matching(path: &str, sheet: Option<&str>, name: &regex::Regex) {
    let Ok(mut wb) = open_workbook_auto(path) else { return };
    let sheet = sheet.map(String::from).unwrap_or_else(|| wb.sheet_names()[0].clone());
    let Ok(r) = wb.worksheet_range(&sheet) else { return };
    let mut head: Vec<String> = Vec::new();
    let mut group: Vec<String> = Vec::new();
    for row in r.rows() {
        let cells: Vec<String> = row.iter().map(|c| match c { Data::Float(f) => format!("{f}"), c => c.to_string().replace('\n', " ") }).collect();
        if cells.iter().any(|c| c == "Utility Number") { head = cells; continue }
        if head.is_empty() { group = cells; continue }
        if !cells.iter().any(|c| name.is_match(c)) { continue }
        println!("-- {} / {sheet}", path.rsplit('/').next().unwrap());
        let mut g = String::new();
        for (i, (h, v)) in head.iter().zip(&cells).enumerate() {
            if let Some(x) = group.get(i).filter(|x| !x.is_empty()) { g = x.clone() }
            if !v.is_empty() && v != "." { println!("   {:<40} {}", if i >= 9 { format!("{g}: {h}") } else { h.clone() }, v) }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (dir, name) = (&args[1], regex::Regex::new(&args[2]).unwrap());
    let year = dir.trim_end_matches('/').rsplit('/').next().unwrap();
    for (file, sheet) in [("Sales_Ult_Cust", Some("States")), ("Operational_Data", None), ("Reliability", None)] {
        rows_matching(&format!("{dir}/{file}_{year}.xlsx"), sheet, &name);
    }
}

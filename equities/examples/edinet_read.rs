//! Every figure the EDINET reader reads from cached reports
//! (<cache>/<E-code>/<doc>/XBRL_TO_CSV/jpcrp…csv), one per line ("company
//! doc date period item value"), sorted: diff two runs to see what a
//! change to the items' labels or elements reads differently. Every Nth
//! company (default 1, all).
//!     cargo run --release -p equities --example edinet_read -- CACHE [N]
use std::path::Path;

use equities::item::{Filed, Source};
use equities::sources::edinet::report::{read_csv, Kind};
use equities::{Issuer, Ticker};

/// The report's kind and period end, from its file name
/// ("jpcrp030000-asr-001_E00004-000_2020-05-31_02_2022-10-28.csv").
fn kind_and_end(name: &str) -> Option<(Kind, chrono::NaiveDate)> {
    let parts: Vec<&str> = name.split(['-', '_']).collect();
    let kind = match parts.get(1).copied()? {
        "asr" => Kind::Annual,
        "ssr" => Kind::Semiannual,
        q if q.len() == 3 && q.starts_with('q') && q.ends_with('r') => Kind::Quarterly(q[1..2].parse().ok()?),
        _ => return None,
    };
    let end = name.split('_').nth(2).and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())?;
    Some((kind, end))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let cache = args.next().expect("usage: edinet_read CACHE [N]");
    let every: usize = args.next().map(|n| n.parse().expect("N")).unwrap_or(1);
    let mut lines = Vec::new();
    let mut companies: Vec<_> = std::fs::read_dir(&cache).expect("the cache").flatten().map(|d| d.path()).filter(|p| p.is_dir()).collect();
    companies.sort();
    for dir in companies.into_iter().step_by(every) {
        let code = dir.file_name().unwrap().to_string_lossy().into_owned();
        let mut docs: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|d| d.path()).collect();
        docs.sort();
        for doc in docs {
            let csv = doc.join("XBRL_TO_CSV");
            let Ok(entries) = std::fs::read_dir(&csv) else { continue };
            let names: Vec<String> = entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            let Some((kind, end)) = names.iter().filter(|n| n.starts_with("jpcrp")).find_map(|n| kind_and_end(n)) else { continue };
            let id = doc.file_name().unwrap().to_string_lossy().into_owned();
            let filed = Filed { accession: id.clone(), filed: chrono::NaiveDate::MIN, source: Source::Edinet, form: String::new(), period_end: Some(end) };
            let files: Vec<(String, Box<dyn std::io::Read>)> = names.iter().filter_map(|n| {
                let f = std::fs::File::open(Path::new(&csv).join(n)).ok()?;
                Some((n.clone(), Box::new(f) as Box<dyn std::io::Read>))
            }).collect();
            match read_csv(&filed, kind, Ticker::new(&code), Issuer::edinet(&code), files) {
                Ok(reported) => for x in reported {
                    lines.push(format!("{code} {id} {} {:?} {:?} {}", x.date, x.p, x.item, x.val));
                },
                Err(e) => lines.push(format!("{code} {id} error {e}")),
            }
        }
    }
    lines.sort();
    for l in lines { println!("{l}") }
}

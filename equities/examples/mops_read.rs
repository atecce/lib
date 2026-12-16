//! Every figure the MOPS reader reads from cached report pages
//! (<cache>/<company>/<year>Q<n>.html), one per line ("company page date
//! period item value"), sorted: diff two runs to see what a change to the
//! items' labels reads differently.
//!     cargo run --release -p equities --example mops_read -- CACHE
use std::path::Path;

use equities::item::{Filed, Source};
use equities::sources::mops::report::read_page;
use equities::Ticker;

fn main() {
    let cache = std::env::args().nth(1).expect("usage: mops_read CACHE");
    let mut lines = Vec::new();
    let mut companies: Vec<_> = std::fs::read_dir(&cache).expect("the cache").flatten().map(|d| d.path()).filter(|p| p.is_dir()).collect();
    companies.sort();
    for dir in companies {
        let company = dir.file_name().unwrap().to_string_lossy().into_owned();
        let mut pages: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|d| d.path())
            .filter(|p| p.extension().is_some_and(|e| e == "html")).collect();
        pages.sort();
        for page in pages {
            let name = page.file_stem().unwrap().to_string_lossy().into_owned();
            let filed = Filed { accession: format!("{company}-{name}"), filed: chrono::NaiveDate::MIN, source: Source::Mops, form: name.clone(), period_end: None };
            let Ok(file) = std::fs::File::open(Path::new(&page)) else { continue };
            match read_page(&filed, Ticker::new(&company), file) {
                Ok(reported) => for x in reported {
                    lines.push(format!("{company} {name} {} {:?} {:?} {}", x.date, x.p, x.item, x.val));
                },
                Err(e) => lines.push(format!("{company} {name} error {e}")),
            }
        }
    }
    lines.sort();
    for l in lines { println!("{l}") }
}

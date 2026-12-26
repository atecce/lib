//! Every figure the EDGAR reader reads from cached filings, one per line
//! ("cik accession statement date period item value"), sorted: diff two
//! runs to see what a change to the items' labels or elements reads
//! differently.
//!     cargo run --release -p equities --example edgar_read -- CACHE CIK...
use std::path::Path;

use equities::sources::edgar::filing;
use equities::{Issuer, Reader as _, Ticker};

fn main() {
    let mut args = std::env::args().skip(1);
    let cache = args.next().expect("usage: edgar_read CACHE CIK...");
    let mut lines = Vec::new();
    for cik in args {
        let number: u64 = cik.parse().expect("a CIK");
        let Ok(dirs) = std::fs::read_dir(Path::new(&cache).join(&cik)) else { continue };
        let mut dirs: Vec<_> = dirs.flatten().map(|d| d.path()).collect();
        dirs.sort();
        for dir in dirs {
            let Ok(summary) = std::fs::read_to_string(dir.join("FilingSummary.xml")) else { continue };
            let accession = dir.file_name().unwrap().to_string_lossy().into_owned();
            let at = dir.clone();
            let pages: filing::Pages = Box::new(move |name| Ok(std::fs::read_to_string(at.join(name))?));
            let mut r = filing::reader(&accession, &summary, Ticker::new(&cik), Issuer::Sec(number), pages);
            let read = [
                ("balance", r.process_balance_sheet()),
                ("income", r.process_income_statement()),
                ("cash", r.process_cash_flow_statement()),
            ];
            for (statement, result) in read {
                match result {
                    Ok(reported) => for x in reported {
                        lines.push(format!("{cik} {accession} {statement} {} {:?} {:?} {}", x.date, x.p, x.item, x.val));
                    },
                    Err(e) => lines.push(format!("{cik} {accession} {statement} error {e}")),
                }
            }
        }
    }
    lines.sort();
    for l in lines { println!("{l}") }
}

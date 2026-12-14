//! Perl's functions held to their Rust promotions: the same input, the same
//! bytes out. Over the filings the statement specs read (the primary
//! documents of Tesla's, NVIDIA's, Apple's, Goldman's, JPMorgan's and
//! Berkshire's 10-Qs and 10-Ks in EDGAR_CACHE): run on demand,
//!
//!     EDGAR_CACHE=~/optimates/data/edgar/cache cargo test -p perl -- --ignored

use std::path::{Path, PathBuf};

/// The companies whose filings the specs read, by CIK.
const CIKS: [&str; 6] = ["1318605", "1045810", "320193", "886982", "19617", "1067983"];

/// Each company's filings' primary documents (not the XBRL viewer's R
/// pages).
fn filings(cache: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for cik in CIKS {
        let Ok(accessions) = std::fs::read_dir(cache.join(cik)) else { continue };
        for accession in accessions.flatten() {
            let Ok(files) = std::fs::read_dir(accession.path()) else { continue };
            for file in files.flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                let viewer = name.starts_with('R') && name[1..].trim_end_matches(".htm").chars().all(|c| c.is_ascii_digit());
                if name.ends_with(".htm") && !viewer {
                    found.push(file.path());
                }
            }
        }
    }
    found.sort();
    found
}

#[test]
#[ignore]
fn tables_promoted_byte_for_byte() {
    let Some(cache) = std::env::var_os("EDGAR_CACHE").map(PathBuf::from) else { return };
    let modules = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../equities/perl");
    let perl = perl::Interpreter::new(&modules).unwrap();
    perl.require("Tables").unwrap();
    let (mut compared, mut differ) = (0, Vec::new());
    for file in filings(&cache) {
        let html = std::fs::read(&file).unwrap();
        let by_perl = perl.call_bytes("Tables::text", &[&html]).unwrap().unwrap_or_default();
        if by_perl != equities::html::tables(&html) {
            differ.push(file.display().to_string());
        }
        compared += 1;
    }
    eprintln!("{compared} filings compared");
    assert!(compared > 0);
    assert!(differ.is_empty(), "{} of {compared} differ, the first: {:?}", differ.len(), &differ[..differ.len().min(5)]);
}

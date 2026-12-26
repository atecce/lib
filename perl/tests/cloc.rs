//! cloc called as a Perl module (equities/perl/Cloc.pm) in an embedded
//! interpreter: its JSON report for this crate's own source, twice in one
//! interpreter (cloc ends with exit, which Cloc turns into a caught die).
//! Skipped where cloc isn't installed (brew install cloc, or CLOC_SCRIPT).

use std::path::PathBuf;

#[test]
fn counts_this_crate_twice_in_one_interpreter() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let perl = perl::Interpreter::new(&root.join("../equities/perl")).unwrap();
    perl.require("Cloc").unwrap();
    let src = root.join("src");
    let src = src.to_str().unwrap();
    let first = match perl.call("Cloc::json", &[src]) {
        Ok(Some(report)) => report,
        Err(perl::Error::Died(m)) if m.contains("no cloc") => return,
        other => panic!("{other:?}"),
    };
    // This crate's Rust (lib.rs) and C (embed.c), each with code lines.
    for language in ["\"Rust\"", "\"C\""] {
        assert!(first.contains(language), "{language} missing from {first}");
    }
    assert!(first.contains("\"SUM\"") && first.contains("\"code\""), "{first}");
    // The interpreter lives on; a narrower count, the same way.
    let rust = perl.call("Cloc::json", &[src, "--include-lang=Rust"]).unwrap().unwrap();
    assert!(rust.contains("\"Rust\"") && !rust.contains("\"C\""), "{rust}");
}

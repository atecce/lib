//! Every figure in lib's hand-kept tables traced to a document and quoted
//! from it (src/*_evidence.tsv, src/documents.tsv; perl/provenance-check.pl).
//! Where the archive of documents isn't on this machine, the checker says
//! so and checks the rest. Skipped where there's no perl.

#[test]
fn every_figure_is_quoted_from_its_document() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let Ok(out) = std::process::Command::new("perl").arg(format!("{dir}/perl/provenance-check.pl")).output() else { return };
    let said = String::from_utf8_lossy(&out.stdout);
    let problems: Vec<&str> = said.lines().filter(|l| !l.starts_with("provenance-check: no archive")).collect();
    assert!(out.status.success() && problems.is_empty(), "{}{}", problems.join("\n"), String::from_utf8_lossy(&out.stderr));
}

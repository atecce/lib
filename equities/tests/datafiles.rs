//! lib's hand-kept data files (src/*.txt, src/*.tsv that declare a "#!"
//! line) hold to what they declare: their columns, a key once, sorted
//! where they say so (perl/datafiles-check.pl). Skipped where there's no
//! perl.

#[test]
fn every_data_file_holds_to_its_declaration() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let Ok(out) = std::process::Command::new("perl").arg(format!("{dir}/perl/datafiles-check.pl")).output() else { return };
    let problems = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && problems.is_empty(), "{problems}{}", String::from_utf8_lossy(&out.stderr));
}

/// And the checker finds what it should: a short row, a key twice, rows
/// out of order, a comment among the rows, no trailing newline.
#[test]
fn the_checker_finds_each_problem() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let path = std::env::temp_dir().join(format!("datafiles-check-{}.tsv", std::process::id()));
    std::fs::write(&path, "# a file\n#! columns=2 key=1 sorted\nb\t1\na\t2\na\t3\nc\n# late\nd\t4").unwrap();
    let Ok(out) = std::process::Command::new("perl").arg(format!("{dir}/perl/datafiles-check.pl")).arg(&path).output() else { return };
    let _ = std::fs::remove_file(&path);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success());
    for what in ["no trailing newline", "out of order", "again (line 4)", "1 fields, not 2", "a comment or blank line among the rows"] {
        assert!(said.contains(what), "missing \"{what}\" in:\n{said}");
    }
}

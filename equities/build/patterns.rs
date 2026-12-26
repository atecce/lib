// src/patterns/*.txt, the named regexes lib's Perl and Rust share
// (equities::patterns, perl/Patterns.pm), concatenated in their names'
// order into OUT_DIR/patterns.txt, each file's lines after a "# file:
// NAME" line, so a pattern's error names its file. One file a domain, so
// tracks adding patterns to different domains don't touch one file.
use std::path::Path;

pub fn generate() {
    // The manifest's folder as cargo gives it at run time: a build script
    // compiled in another worktree (the cache shares them) still reads this one's.
    let dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("src/patterns");
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir).expect("src/patterns").flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    let mut out = String::new();
    for f in &files {
        let name = f.file_name().unwrap().to_string_lossy();
        println!("cargo::rerun-if-changed={}", f.display());
        out.push_str(&format!("# file: {name}\n"));
        let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{name}: {e}"));
        out.push_str(&text);
        if !text.ends_with('\n') { out.push('\n') }
    }
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("patterns.txt"), out).unwrap();
}

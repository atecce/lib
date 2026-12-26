//! Named regular expressions shared with lib's Perl (perl/Patterns.pm):
//! src/patterns/*.txt, a file a domain (core, xbrl, releases,
//! agreements...), each pattern a name, a regex in the dialect both
//! languages share, and examples it must and mustn't match. Declared once,
//! used by name in either language; the tests hold both to the examples. A
//! name is one across all the files.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

/// The files, in their names' order, as one text (build.rs: each file's
/// lines after a "# file: NAME" line), as both languages read them.
pub const SOURCE: &str = include_str!(concat!(env!("OUT_DIR"), "/patterns.txt"));

/// A pattern: its regex, and its examples (whether each should match).
pub struct Pattern {
    pub regex: Regex,
    pub examples: Vec<(bool, &'static str)>,
}

/// Every pattern, by name.
pub static PATTERNS: LazyLock<HashMap<&'static str, Pattern>> = LazyLock::new(|| parse(SOURCE).expect("src/patterns/"));

/// The pattern `name`'s regex. Panics on a name that isn't there: names
/// are the code's, not the data's.
pub fn pattern(name: &str) -> &'static Regex {
    &PATTERNS.get(name).unwrap_or_else(|| panic!("no pattern {name} in src/patterns/")).regex
}

/// The patterns of a text in src/patterns' layout: a "# file: NAME" line
/// starts a file, so an error says "NAME:LINE"; without one, "line LINE".
pub fn parse(source: &'static str) -> Result<HashMap<&'static str, Pattern>, String> {
    let mut out: HashMap<&'static str, Pattern> = HashMap::new();
    let mut last: Option<&'static str> = None;
    let (mut file, mut start) = (None::<&str>, 0usize);
    for (n, line) in source.lines().enumerate() {
        if let Some(name) = line.strip_prefix("# file: ") { (file, start) = (Some(name), n + 1); continue }
        let at = match file { Some(f) => format!("{f}:{}", n + 1 - start), None => format!("line {}", n + 1) };
        if line.trim().is_empty() || line.trim_start().starts_with('#') { continue }
        if let Some(text) = line.strip_prefix("+ ").or_else(|| line.strip_prefix("- ")) {
            let name = last.ok_or(format!("{at}: an example before any pattern"))?;
            out.get_mut(name).unwrap().examples.push((line.starts_with('+'), text));
        } else if let Some((name, re)) = line.split_once('\t') {
            if out.contains_key(name) { return Err(format!("{at}: {name} twice")) }
            let regex = Regex::new(re).map_err(|e| format!("{at}: {name}: {e}"))?;
            out.insert(name, Pattern { regex, examples: Vec::new() });
            last = Some(name);
        } else {
            return Err(format!("{at}: neither a pattern (NAME<TAB>REGEX) nor an example (+ or -)"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    /// Every pattern compiles here, and matches its examples as they say.
    #[test]
    fn every_example_agrees_in_rust() {
        let mut wrong = Vec::new();
        for (name, p) in super::PATTERNS.iter() {
            for &(want, text) in &p.examples {
                if p.regex.is_match(text) != want { wrong.push(format!("{name} {} \"{text}\"", if want { "misses" } else { "matches" })) }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(super::pattern("report_date").captures("Sep. 30, 2026 USD ($)").is_some_and(|c| &c[3] == "2026"));
    }

    /// A name twice across files is an error that names the second file.
    #[test]
    fn a_name_is_one_across_files() {
        let e = super::parse("# file: a.txt\nx\t.\n# file: b.txt\n\nx\t.\n").err().unwrap();
        assert_eq!(e, "b.txt:2: x twice");
    }

    /// And in Perl (perl/Patterns.pm's check, on the same files): the two
    /// languages agree on every example, and read the same names. Skipped
    /// where there's no perl.
    #[test]
    fn every_example_agrees_in_perl() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/perl");
        let Ok(out) = std::process::Command::new("perl").args(["-I", dir, "-MPatterns", "-e", "binmode STDOUT, ':utf8'; print Patterns::check()"]).output() else { return };
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let wrong = String::from_utf8_lossy(&out.stdout);
        assert!(wrong.is_empty(), "{wrong}");
        let Ok(names) = std::process::Command::new("perl").args(["-I", dir, "-MPatterns", "-e", "print join(\"\\n\", sort(Patterns::names()))"]).output() else { return };
        let mut ours: Vec<&str> = super::PATTERNS.keys().copied().collect();
        ours.sort();
        assert_eq!(String::from_utf8_lossy(&names.stdout), ours.join("\n"));
    }
}

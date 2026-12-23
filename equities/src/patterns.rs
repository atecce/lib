//! Named regular expressions shared with lib's Perl (perl/Patterns.pm):
//! src/patterns.txt, each a name, a regex in the dialect both languages
//! share, and examples it must and mustn't match. Declared once, used by
//! name in either language; the tests hold both to the examples.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

/// The file, as both languages read it.
pub const SOURCE: &str = include_str!("patterns.txt");

/// A pattern: its regex, and its examples (whether each should match).
pub struct Pattern {
    pub regex: Regex,
    pub examples: Vec<(bool, &'static str)>,
}

/// Every pattern, by name.
pub static PATTERNS: LazyLock<HashMap<&'static str, Pattern>> = LazyLock::new(|| parse(SOURCE).expect("src/patterns.txt"));

/// The pattern `name`'s regex. Panics on a name that isn't there: names
/// are the code's, not the data's.
pub fn pattern(name: &str) -> &'static Regex {
    &PATTERNS.get(name).unwrap_or_else(|| panic!("no pattern {name} in src/patterns.txt")).regex
}

/// The patterns of a file in patterns.txt's layout.
pub fn parse(source: &'static str) -> Result<HashMap<&'static str, Pattern>, String> {
    let mut out: HashMap<&'static str, Pattern> = HashMap::new();
    let mut last: Option<&'static str> = None;
    for (n, line) in source.lines().enumerate() {
        let at = n + 1;
        if line.trim().is_empty() || line.trim_start().starts_with('#') { continue }
        if let Some(text) = line.strip_prefix("+ ").or_else(|| line.strip_prefix("- ")) {
            let name = last.ok_or(format!("line {at}: an example before any pattern"))?;
            out.get_mut(name).unwrap().examples.push((line.starts_with('+'), text));
        } else if let Some((name, re)) = line.split_once('\t') {
            if out.contains_key(name) { return Err(format!("line {at}: {name} twice")) }
            let regex = Regex::new(re).map_err(|e| format!("line {at}: {name}: {e}"))?;
            out.insert(name, Pattern { regex, examples: Vec::new() });
            last = Some(name);
        } else {
            return Err(format!("line {at}: neither a pattern (NAME<TAB>REGEX) nor an example (+ or -)"));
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

    /// And in Perl (perl/Patterns.pm's check, on the same file): the two
    /// languages agree on every example. Skipped where there's no perl.
    #[test]
    fn every_example_agrees_in_perl() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/perl");
        let Ok(out) = std::process::Command::new("perl").args(["-I", dir, "-MPatterns", "-e", "binmode STDOUT, ':utf8'; print Patterns::check()"]).output() else { return };
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let wrong = String::from_utf8_lossy(&out.stdout);
        assert!(wrong.is_empty(), "{wrong}");
    }
}

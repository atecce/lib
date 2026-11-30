//! The store's tables, one text for Postgres (the server) and SQLite (the
//! devices): observed values only (schema/001_observed.sql). The
//! implementations of the store apply these in order and record each.

/// The migrations, in order: (name, SQL).
pub const MIGRATIONS: &[(&str, &str)] = &[
    ("001_observed", include_str!("../schema/001_observed.sql")),
];

/// Each statement of a migration, for drivers that run one at a time:
/// split at semicolons ending a line, comments and blank lines dropped.
pub fn statements(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for line in sql.lines() {
        let line = line.split("--").next().unwrap_or("").trim_end();
        if line.trim().is_empty() { continue }
        current.push_str(line);
        current.push('\n');
        if line.ends_with(';') {
            out.push(current.trim().trim_end_matches(';').to_string());
            current.clear();
        }
    }
    if !current.trim().is_empty() { out.push(current.trim().to_string()) }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn splits_the_observed_schema() {
        let s = super::statements(super::MIGRATIONS[0].1);
        assert_eq!(s.iter().filter(|s| s.starts_with("CREATE TABLE")).count(), 19);
        assert!(s.iter().all(|s| !s.contains(';') && !s.contains("--")));
    }
}

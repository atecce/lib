//! equities' store on SQLite: a database file with equities::schema's
//! tables, migrated on open.

use rusqlite::Connection;

pub use rusqlite;

/// Open (or create) the database at `path` (":memory:" for one in memory),
/// with foreign keys enforced, and apply the migrations it hasn't had.
pub fn open(path: &str) -> rusqlite::Result<Connection> {
    let mut db = Connection::open(path)?;
    db.pragma_update(None, "foreign_keys", "ON")?;
    if path != ":memory:" { db.pragma_update(None, "journal_mode", "WAL")?; }
    migrate(&mut db)?;
    Ok(db)
}

/// Apply equities::schema's migrations not yet recorded, each in its own
/// transaction; returns the names applied.
pub fn migrate(db: &mut Connection) -> rusqlite::Result<Vec<&'static str>> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations (name text PRIMARY KEY, applied_at text NOT NULL)")?;
    let mut applied = Vec::new();
    for (name, sql) in equities::schema::MIGRATIONS {
        let done: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM schema_migrations WHERE name = ?1)", [name], |r| r.get(0))?;
        if done { continue }
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.execute("INSERT INTO schema_migrations (name, applied_at) VALUES (?1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))", [name])?;
        tx.commit()?;
        applied.push(*name);
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_once_and_keeps_dates_and_keys() {
        let mut db = open(":memory:").unwrap();
        assert!(migrate(&mut db).unwrap().is_empty());   // already applied on open
        let tables: i64 = db.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name <> 'schema_migrations'", [], |r| r.get(0)).unwrap();
        assert_eq!(tables, 19);
        db.execute("INSERT INTO issuer (id, name, cik) VALUES (1, 'Apple Inc.', 320193)", []).unwrap();
        let end = chrono::NaiveDate::from_ymd_opt(2025, 9, 27).unwrap();
        db.execute("INSERT INTO filing VALUES ('0000320193-25-000079', 1, 'edgar', '10-K', ?1, ?1)", [end]).unwrap();
        db.execute("INSERT INTO fact VALUES (1, 'Revenue', '12m', ?1, 'USD', 416.161e9, '0000320193-25-000079')", [end]).unwrap();
        let back: chrono::NaiveDate = db.query_row("SELECT period_end FROM fact", [], |r| r.get(0)).unwrap();
        assert_eq!(back, end);
        // A fact for a filing the store doesn't have is refused.
        assert!(db.execute("INSERT INTO fact VALUES (1, 'Revenue', '3m', ?1, 'USD', 1.0, 'nope')", [end]).is_err());
    }
}

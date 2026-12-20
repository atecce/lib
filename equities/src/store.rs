//! The store's interface: what is kept (equities::schema's observed tables)
//! and the questions asked of it, with the SQL that answers each, written
//! once. pg::Store (the server's Postgres) and sqlite::Store (the devices'
//! files), in atecce/optimates' data/pg and data/sqlite, implement `Store` by
//! running these same texts;
//! everything derived is equities' to compute from what they return.
//!
//! The texts number their parameters `$1`, `$2`, ... as Postgres does;
//! [`numbered_for_sqlite`] turns them into SQLite's `?1`, `?2`.

use chrono::NaiveDate;

use crate::listing::Report;

/// A company that files.
#[derive(Clone, Debug, PartialEq)]
pub struct IssuerRow {
    pub id: i32,
    pub name: String,
    pub cik: Option<i64>,
    pub edinet_code: Option<String>,
    pub mops_code: Option<String>,
    pub sic: Option<String>,
}

/// A ticker of an issuer.
#[derive(Clone, Debug, PartialEq)]
pub struct ListingRow {
    pub ticker: String,
    pub issuer_id: i32,
    pub exchange: Option<String>,
    pub currency: String,
}

/// A report as filed.
#[derive(Clone, Debug, PartialEq)]
pub struct FilingRow {
    pub accession: String,
    pub issuer_id: i32,
    /// "edgar", "edinet" or "mops" (listing::Source::name).
    pub source: String,
    pub form: String,
    pub period_end: Option<NaiveDate>,
    pub filed_at: NaiveDate,
}

/// A value as one filing reported it.
#[derive(Clone, Debug, PartialEq)]
pub struct FactRow {
    pub issuer_id: i32,
    pub item: String,
    pub period: String,
    pub period_end: NaiveDate,
    pub currency: String,
    pub value: f64,
    pub accession: String,
}

/// A day's price of a listing, as traded: one record for the source (read
/// straight from Tiingo's reply, whose names the serde attributes carry),
/// the stores (pg, sqlite) and the apps (uniffi). Adjusted series, splits
/// and returns are computed from these.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, uniffi::Record)]
pub struct Price {
    /// Not in Tiingo's reply (it's per listing): set by whoever read it.
    #[serde(default)]
    pub ticker: String,
    /// Tiingo writes "2021-10-01T00:00:00.000Z".
    #[serde(deserialize_with = "day_of_timestamp")]
    pub date: NaiveDate,
    pub close: f64,
    #[serde(rename = "adjClose")]
    pub adj_close: Option<f64>,
    /// Above 1 on the day a split takes effect: 3.0 for Tesla's 3-for-1.
    #[serde(rename = "splitFactor", default = "one")]
    pub split_factor: f64,
    #[serde(rename = "divCash", default)]
    pub dividend: f64,
}

fn one() -> f64 { 1.0 }

/// The day of a timestamp written "2021-10-01T00:00:00.000Z" (or a bare day).
fn day_of_timestamp<'de, D: serde::Deserializer<'de>>(d: D) -> Result<NaiveDate, D::Error> {
    let s = <String as serde::Deserialize>::deserialize(d)?;
    s.get(..10).and_then(|day| NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
        .ok_or_else(|| serde::de::Error::custom(format!("not a day: {}", s)))
}

/// The store. Writes are idempotent: what is already there is kept (a
/// filing never changes once filed; a fact is keyed by its filing).
pub trait Store {
    type Error: std::error::Error + Send + Sync + 'static;

    /// The issuer with this CIK, if stored.
    fn issuer_by_cik(&mut self, cik: i64) -> Result<Option<IssuerRow>, Self::Error>;
    /// The issuer with this MOPS company code ("2330"), if stored.
    fn issuer_by_mops_code(&mut self, code: &str) -> Result<Option<IssuerRow>, Self::Error>;
    /// The issuer with this id, if stored.
    fn issuer(&mut self, id: i32) -> Result<Option<IssuerRow>, Self::Error>;
    /// The accessions of an issuer's stored filings: what a sync needn't fetch.
    fn accessions(&mut self, issuer_id: i32) -> Result<Vec<String>, Self::Error>;
    /// Add an issuer (its id the next free one), returning it.
    fn add_issuer(&mut self, name: &str, cik: Option<i64>, sic: Option<&str>) -> Result<IssuerRow, Self::Error>;
    /// Add an issuer known by its MOPS company code (Taiwan's listings).
    fn add_mops_issuer(&mut self, name: &str, code: &str) -> Result<IssuerRow, Self::Error>;
    /// The issuer with this EDINET code ("E02144"), if stored.
    fn issuer_by_edinet_code(&mut self, code: &str) -> Result<Option<IssuerRow>, Self::Error>;
    /// Add an issuer known by its EDINET code (Tokyo's listings).
    fn add_edinet_issuer(&mut self, name: &str, code: &str) -> Result<IssuerRow, Self::Error>;
    fn put_listing(&mut self, listing: &ListingRow) -> Result<(), Self::Error>;
    fn listing(&mut self, ticker: &str) -> Result<Option<ListingRow>, Self::Error>;
    fn put_filing(&mut self, filing: &FilingRow) -> Result<(), Self::Error>;
    /// Add facts, in one transaction; returns how many were new.
    fn put_facts(&mut self, facts: &[FactRow]) -> Result<usize, Self::Error>;
    /// Every report of an issuer's values from `source`, sorted by value
    /// (item, period, period end, currency) for listing::choose_sorted.
    fn reports(&mut self, issuer_id: i32, source: &str) -> Result<Vec<Report>, Self::Error>;
    fn put_prices(&mut self, prices: &[Price]) -> Result<usize, Self::Error>;
    /// A listing's prices, oldest first.
    fn prices(&mut self, ticker: &str) -> Result<Vec<Price>, Self::Error>;
}

/// The SQL each method runs, the same text for both databases.
pub mod sql {
    pub const ISSUER_BY_CIK: &str =
        "SELECT id, name, cik, edinet_code, mops_code, sic FROM issuer WHERE cik = $1";
    pub const ISSUER_BY_MOPS_CODE: &str =
        "SELECT id, name, cik, edinet_code, mops_code, sic FROM issuer WHERE mops_code = $1";
    pub const ISSUER: &str =
        "SELECT id, name, cik, edinet_code, mops_code, sic FROM issuer WHERE id = $1";
    pub const ACCESSIONS: &str =
        "SELECT accession FROM filing WHERE issuer_id = $1";
    pub const ADD_ISSUER: &str =
        "INSERT INTO issuer (id, name, cik, sic) SELECT coalesce(max(id), 0) + 1, $1, $2, $3 FROM issuer
         RETURNING id, name, cik, edinet_code, mops_code, sic";
    pub const ISSUER_BY_EDINET_CODE: &str =
        "SELECT id, name, cik, edinet_code, mops_code, sic FROM issuer WHERE edinet_code = $1";
    pub const ADD_EDINET_ISSUER: &str =
        "INSERT INTO issuer (id, name, edinet_code) SELECT coalesce(max(id), 0) + 1, $1, $2 FROM issuer
         RETURNING id, name, cik, edinet_code, mops_code, sic";
    pub const ADD_MOPS_ISSUER: &str =
        "INSERT INTO issuer (id, name, mops_code) SELECT coalesce(max(id), 0) + 1, $1, $2 FROM issuer
         RETURNING id, name, cik, edinet_code, mops_code, sic";
    pub const PUT_LISTING: &str =
        "INSERT INTO listing (ticker, issuer_id, exchange, currency) VALUES ($1, $2, $3, $4)
         ON CONFLICT (ticker) DO UPDATE SET issuer_id = excluded.issuer_id, exchange = excluded.exchange, currency = excluded.currency";
    pub const LISTING: &str =
        "SELECT ticker, issuer_id, exchange, currency FROM listing WHERE ticker = $1";
    pub const PUT_FILING: &str =
        "INSERT INTO filing (accession, issuer_id, source, form, period_end, filed_at) VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (accession) DO NOTHING";
    pub const PUT_FACT: &str =
        "INSERT INTO fact (issuer_id, item, period, period_end, currency, value, accession) VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT DO NOTHING";
    pub const REPORTS: &str =
        "SELECT f.item, f.period, f.period_end, f.currency, f.value, g.filed_at, g.accession
         FROM fact f JOIN filing g ON g.accession = f.accession
         WHERE f.issuer_id = $1 AND g.source = $2
         ORDER BY f.item, f.period, f.period_end, f.currency";
    pub const PUT_PRICE: &str =
        "INSERT INTO price (ticker, date, close, adj_close, split_factor, dividend) VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (ticker, date) DO UPDATE SET close = excluded.close, adj_close = excluded.adj_close,
             split_factor = excluded.split_factor, dividend = excluded.dividend";
    pub const PRICES: &str =
        "SELECT ticker, date, close, adj_close, split_factor, dividend FROM price WHERE ticker = $1 ORDER BY date";
}

/// A text's `$1`, `$2`, ... as SQLite's `?1`, `?2`, ... (SQLite reads `$1`
/// as a name, numbered by first appearance, not by its digits).
pub fn numbered_for_sqlite(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut chars = sql.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && chars.peek().is_some_and(|d| d.is_ascii_digit()) { out.push('?') } else { out.push(c) }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers_parameters_for_sqlite() {
        assert_eq!(super::numbered_for_sqlite("WHERE a = $2 AND b = $1 AND c = '$x'"), "WHERE a = ?2 AND b = ?1 AND c = '$x'");
    }
}

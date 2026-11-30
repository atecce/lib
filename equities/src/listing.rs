//! What the store decides about a listing, as pure rules: which source's
//! filings count for it, which currency it reports and trades in, whether
//! it reports quarters, which period its flows are shown in, and which of
//! a value's reports (the first, or the latest) a question wants. These
//! were Postgres functions and views (atecce/optimates' data/store
//! migrations 001–011); as Rust, the server's Postgres and the devices'
//! SQLite answer the same questions the same way, from plain rows.

use std::collections::HashMap;

/// Where a listing's filings come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Edgar,
    Edinet,
    Mops,
}

impl Source {
    /// By the ticker's exchange suffix: ".TW" Taiwan (MOPS), ".T" Tokyo
    /// (EDINET), anything else the SEC (EDGAR).
    pub fn of(ticker: &str) -> Source {
        let t = ticker.to_ascii_uppercase();
        if t.ends_with(".TW") { Source::Mops } else if t.ends_with(".T") { Source::Edinet } else { Source::Edgar }
    }

    /// As the store writes it in `filing.source`.
    pub fn name(self) -> &'static str {
        match self { Source::Edgar => "edgar", Source::Edinet => "edinet", Source::Mops => "mops" }
    }
}

/// The most frequent of `values`, ties to the first alphabetically; None
/// when there are none. A listing's reporting currency is this over its
/// facts from its source, its market currency over its market rows.
pub fn most_common<'a>(values: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for v in values { *counts.entry(v).or_default() += 1 }
    counts.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0))).map(|(v, _)| v.to_string())
}

/// The period a listing's flows are shown in. `requested` "auto" (or none):
/// quarters ("3m") if it reports them, else years ("12m"). Otherwise the
/// period asked for, if it has revenue for it, else years. `revenue_periods`
/// are the periods it has revenue for, from its source.
pub fn flow_period<'a>(requested: Option<&'a str>, revenue_periods: &[&str]) -> &'a str {
    match requested {
        None | Some("auto") => if revenue_periods.contains(&"3m") { "3m" } else { "12m" },
        Some(p) if revenue_periods.contains(&p) => p,
        Some(_) => "12m",
    }
}

/// One reported value, with the filing it came in: the rows `fact` joined
/// with `filing`.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub item: String,
    pub period: String,
    pub period_end: chrono::NaiveDate,
    pub currency: String,
    pub value: f64,
    pub filed_at: chrono::NaiveDateTime,
    pub accession: String,
}

/// Which of a value's reports a question wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vintage {
    /// As first reported: what the market knew then (valuations, which
    /// must not see the future). The earliest filing; ties to the lower
    /// accession.
    First,
    /// As last reported, restatements included (charts of what happened).
    /// The latest filing; ties to the higher accession.
    Latest,
}

/// One report per value (item, period, period end, currency): the first or
/// the latest, by `vintage`. In the order of `reports` as they first appear.
pub fn choose(reports: Vec<Report>, vintage: Vintage) -> Vec<Report> {
    let mut chosen: Vec<Report> = Vec::new();
    let mut at: HashMap<(String, String, chrono::NaiveDate, String), usize> = HashMap::new();
    for r in reports {
        let key = (r.item.clone(), r.period.clone(), r.period_end, r.currency.clone());
        match at.get(&key) {
            None => { at.insert(key, chosen.len()); chosen.push(r) }
            Some(&i) => {
                let old = &chosen[i];
                let newer = (r.filed_at, &r.accession) > (old.filed_at, &old.accession);
                if newer == (vintage == Vintage::Latest) { chosen[i] = r }
            }
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn sources_by_suffix() {
        assert_eq!(Source::of("2330.tw"), Source::Mops);
        assert_eq!(Source::of("7203.T"), Source::Edinet);
        assert_eq!(Source::of("AAPL"), Source::Edgar);
        assert_eq!(Source::of("BRK-B"), Source::Edgar);
    }

    #[test]
    fn most_common_ties_alphabetically() {
        assert_eq!(most_common(["USD", "JPY", "USD"]), Some("USD".into()));
        assert_eq!(most_common(["USD", "JPY"]), Some("JPY".into()));
        assert_eq!(most_common([]), None);
    }

    #[test]
    fn flow_periods() {
        assert_eq!(flow_period(None, &["3m", "12m"]), "3m");
        assert_eq!(flow_period(Some("auto"), &["12m"]), "12m");
        assert_eq!(flow_period(Some("6m"), &["6m", "12m"]), "6m");
        assert_eq!(flow_period(Some("3m"), &["12m"]), "12m");
    }

    fn report(value: f64, filed: (i32, u32, u32), accession: &str) -> Report {
        Report {
            item: "Revenue".into(), period: "12m".into(), period_end: NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            currency: "USD".into(), value,
            filed_at: NaiveDate::from_ymd_opt(filed.0, filed.1, filed.2).unwrap().and_hms_opt(0, 0, 0).unwrap(),
            accession: accession.into(),
        }
    }

    #[test]
    fn first_and_latest_reports() {
        // Reported in the 10-K, restated a year later, and twice the same day.
        let rs = vec![report(100.0, (2025, 2, 1), "a"), report(90.0, (2026, 2, 1), "c"), report(95.0, (2026, 2, 1), "b")];
        assert_eq!(choose(rs.clone(), Vintage::First)[0].value, 100.0);
        assert_eq!(choose(rs.clone(), Vintage::Latest)[0].value, 90.0);   // same day: the higher accession
        let other = Report { period: "3m".into(), ..report(25.0, (2025, 2, 1), "a") };
        assert_eq!(choose([rs, vec![other]].concat(), Vintage::Latest).len(), 2);
    }
}

//! Results releases as a source: what a company's press release (its
//! results 8-K's EX-99) states that its filings' XBRL doesn't carry. The
//! power a neocloud has active and contracted, a run-rate, a backlog in a
//! release before its 10-Q, revenue from AI where a company names it. Read
//! by perl/releases_rs.pl into releases_filed.rs: each sentence that names
//! a measure and states its figure, the figure nearest the measure's words,
//! the sentence kept as said, so a reading can be checked against its
//! words.
//!
//! A sentence can state a measure about something else (a target, a
//! site's share, a customer's contract): `said` is there to tell, and the
//! companies' modules choose what they take (crwv::energy against these,
//! its test).

use chrono::NaiveDate;

/// What's measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    /// Capacity energized and serving.
    ActivePower,
    /// Capacity secured, to be delivered.
    ContractedPower,
    /// Annualized run-rate revenue.
    RunRate,
    /// Revenue contracted, not yet recognized.
    Backlog,
    /// Revenue from AI, as a company names it.
    AiRevenue,
}

/// Its unit: megawatts, or dollars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Mw, Usd }

/// A sentence of a release, with the figure read from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stated {
    pub ticker: &'static str,
    pub filed: NaiveDate,
    pub accession: &'static str,
    pub document: &'static str,
    pub measure: Measure,
    pub unit: Unit,
    pub value: f64,
    /// Said of the future (a target, guidance, an expectation: src/patterns/releases.txt's
    /// forward), not the quarter.
    pub forward: bool,
    pub said: &'static str,
}

pub use super::releases_filed::STATED;

/// A company's statements of a measure, oldest first.
pub fn of(ticker: &str, measure: Measure) -> Vec<Stated> {
    STATED.iter().filter(|s| s.ticker.eq_ignore_ascii_case(ticker) && s.measure == measure).copied().collect()
}

/// Each release's largest statement of a measure, of the quarter (not
/// what it expects): a release states the company's total and its parts
/// (a site's megawatts, a region's), and the total is the largest. (date
/// filed, value.)
pub fn totals(ticker: &str, measure: Measure) -> Vec<(NaiveDate, f64)> {
    let mut out: Vec<(NaiveDate, f64)> = Vec::new();
    for s in of(ticker, measure).into_iter().filter(|s| !s.forward) {
        match out.last_mut() {
            Some(last) if last.0 == s.filed => last.1 = last.1.max(s.value),
            _ => out.push((s.filed, s.value)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CoreWeave's releases say what crwv::energy transcribed by hand, every
    /// quarter of it its results releases cover: each quarter's active and
    /// contracted power is the total of the release filed in the ten weeks
    /// after it (1.7 GW active, 4.6 GW contracted at 30 September 2026).
    #[test]
    fn releases_agree_with_the_transcriptions() {
        let mut checked = 0;
        for r in crate::companies::crwv::energy::readings() {
            let measure = if r.scope.ends_with("active") { Measure::ActivePower } else { Measure::ContractedPower };
            let Some(release) = totals("CRWV", measure).into_iter()
                .find(|x| x.0 > r.to && (x.0 - r.to).num_days() <= 70) else { continue };
            assert_eq!(Some(release.1), r.capacity_mw, "{} {:?}: {:#?}", r.to, measure, of("CRWV", measure));
            checked += 1;
        }
        assert!(checked >= 10, "only {checked} checked");
    }

    /// Broadcom names its AI revenue in its releases, which its segments
    /// don't: $16.7bn in its third quarter of fiscal 2026, $22.3bn in its
    /// fourth; and its forecast of $8.2bn, made with its fourth quarter of
    /// 2025's, is marked forward.
    #[test]
    fn broadcom_names_its_ai_revenue() {
        let t = totals("AVGO", Measure::AiRevenue);
        let at = |y, m, d| t.iter().find(|x| x.0 == NaiveDate::from_ymd_opt(y, m, d).unwrap()).map(|x| x.1);
        assert_eq!((at(2026, 9, 2), at(2026, 12, 9)), (Some(16.7e9), Some(22.3e9)));
        assert!(of("AVGO", Measure::AiRevenue).iter().any(|s| s.forward && s.value == 8.2e9));
    }
}

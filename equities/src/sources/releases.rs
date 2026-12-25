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
    /// A site's figure, not the company's: the site as named in the
    /// sentence or the heading it sits under (src/patterns/releases.txt's
    /// site, site_heading). Kept, and left out of `totals`.
    pub site: Option<&'static str>,
    pub said: &'static str,
}

pub use super::releases_filed::STATED;

/// A company's statements of a measure, oldest first.
pub fn of(ticker: &str, measure: Measure) -> Vec<Stated> {
    STATED.iter().filter(|s| s.ticker.eq_ignore_ascii_case(ticker) && s.measure == measure).copied().collect()
}

/// Each release's largest statement of a measure, of the quarter (not
/// what it expects) and the company's, not a site's (a site can state more
/// than the company's total of a measure: TeraWulf's Muskie site's
/// contracted gigawatt beside its 839 MW): a release states the company's
/// total and its parts (a region's), and the total is the largest. (date
/// filed, value.)
pub fn totals(ticker: &str, measure: Measure) -> Vec<(NaiveDate, f64)> {
    let mut out: Vec<(NaiveDate, f64)> = Vec::new();
    for s in of(ticker, measure).into_iter().filter(|s| !s.forward && s.site.is_none()) {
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

    /// A site's figure is the site's: CleanSpark's 86 MW under its
    /// "Washington, GA" heading, TeraWulf's Muskie gigawatt and Lake
    /// Mariner's 438 MW beside its 839 MW contracted, Riot's Rockdale
    /// Facility; kept, marked, and out of the totals.
    #[test]
    fn sites_are_not_totals() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let clsk = of("CLSK", Measure::ActivePower);
        assert!(clsk.iter().any(|s| s.value == 86.0 && s.site == Some("Washington, GA")), "{clsk:?}");
        assert!(totals("CLSK", Measure::ActivePower).iter().all(|x| x.1 != 86.0));
        let wulf = totals("WULF", Measure::ContractedPower);
        assert_eq!(wulf.iter().find(|x| x.0 == day(2026, 11, 6)).map(|x| x.1), Some(839.0));
        assert!(of("WULF", Measure::ContractedPower).iter().any(|s| s.site == Some("Muskie") && s.value == 1000.0));
        assert!(totals("RIOT", Measure::ContractedPower).iter().all(|x| x.1 != 125.0));
        // The company's own stay: CoreWeave's active power has no site.
        assert!(of("CRWV", Measure::ActivePower).iter().all(|s| s.site.is_none()));
    }
}

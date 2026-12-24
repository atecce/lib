//! Forecasts registered before their outcomes: what the thesis predicts,
//! written down on a date with its test fixed, and scored only on what
//! arrives after it. A backtest of the thesis on the years before it can't
//! confirm it: the marginal watt and wafer served something else before
//! models did (search, storage, phones), a different regime. And a test
//! fixed beforehand can't be tuned to its outcome (the factor zoo's
//! trouble: Harvey, Liu and Zhu, 2016).
//!
//! Nothing here changes after its registration date but the outcomes read
//! in to score it; a revised test is a new registration.

use chrono::NaiveDate;

/// A registered forecast: what it says, and how it's to be tested.
#[derive(Clone, Copy, Debug)]
pub struct Registration {
    pub id: &'static str,
    pub registered: NaiveDate,
    pub hypothesis: &'static str,
    pub model: &'static str,
    pub rules: &'static [&'static str],
    pub horizon: &'static str,
}

const fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    match NaiveDate::from_ymd_opt(y, m, day) { Some(x) => x, None => panic!("a date") }
}

/// The power scopes the test takes: a company's whole electricity or
/// energy, or its data centers'; not a part (Apple's corporate facilities'
/// alone, its manufacturing's at its suppliers).
pub const SCOPES: &[&str] = &["data centers", "electricity", "total energy"];

/// Revenue per megawatt as Ohlson's other information.
pub static REVENUE_PER_MW: Registration = Registration {
    id: "revenue-per-mw-roe",
    registered: d(2026, 12, 23),
    hypothesis: "Revenue per megawatt drawn (crate::characteristics) carries information about next year's \
                 abnormal earnings beyond this year's: in Ohlson's x(t+1) = ω x(t) + ν(t) + ε, it moves ν. \
                 Two-sided: the thesis (the world grows more physical, power the scarce input) reads either way, \
                 revenue per MW as how well a company uses its power, or its inverse as how physical it is.",
    model: "ROE(t+1) = a + ω ROE(t) + γ ln(revenue per MW drawn)(t) + e, by ordinary least squares; \
            ROE(t) = net income(t) / book equity at the start of year t. γ ≠ 0 at |t| > 3.",
    rules: &[
        "A company-year: a year of power drawn as a sustainability report or filing states it, in a scope of SCOPES.",
        "Revenue over the same twelve months as the power (within six weeks), as first filed.",
        "Net income and book equity from the company's filings (EDGAR's company-concept facts), as first filed.",
        "Book equity positive at the start and end of year t; |ROE(t)| at most 1.",
        "Revenue in US dollars.",
        "Scored only on outcomes (year t+1) ending after the registration date.",
        "Scored once ten company-years qualify; none before.",
    ],
    horizon: "Each year's outcomes as filed, from the 2026 fiscal years on; first scorable when ten qualify, \
              likely with the 2027 filings.",
};

/// A company-year recorded at registration: its year t as known then, its
/// outcome (t+1) still to come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recorded {
    pub ticker: &'static str,
    pub power_year_end: NaiveDate,
    pub roe: f64,
    /// Dollars a year per MW drawn.
    pub revenue_per_mw: f64,
    pub scope: &'static str,
}

/// Recorded at registration (examples/ohlson_power --snapshot, 23
/// December 2026).
pub static RECORDED: &[Recorded] = &[
    Recorded { ticker: "GOOGL", power_year_end: d(2025, 12, 31), roe: 0.4066, revenue_per_mw: 83196435.0, scope: "data centers" },
    Recorded { ticker: "ORCL", power_year_end: d(2026, 5, 31), roe: 0.8355, revenue_per_mw: 67130939.0, scope: "total energy" },
    Recorded { ticker: "META", power_year_end: d(2025, 12, 31), roe: 0.3310, revenue_per_mw: 71788103.0, scope: "data centers" },
    Recorded { ticker: "TXN", power_year_end: d(2025, 12, 31), roe: 0.2959, revenue_per_mw: 36089960.0, scope: "total energy" },
    Recorded { ticker: "EQIX", power_year_end: d(2025, 12, 31), roe: 0.0998, revenue_per_mw: 9727822.0, scope: "electricity" },
    // Not recorded: GlobalFoundries' 2025 (not all its figures in EDGAR's
    // concept facts yet); Microsoft's and Micron's next years of power
    // aren't published yet (their fiscal 2026); Apple's scope is a part.
];

/// A scorable company-year: its year t and its outcome.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    pub ticker: String,
    pub power_year_end: NaiveDate,
    pub roe: f64,
    pub revenue_per_mw: f64,
    pub roe_next: f64,
    pub outcome_year_end: NaiveDate,
}

/// Whether a company-year counts under the registration's rules.
pub fn qualifies(r: &Registration, o: &Observation) -> bool {
    o.outcome_year_end > r.registered && o.roe.abs() <= 1.0 && o.revenue_per_mw > 0.0
}

/// The test's result.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    pub n: usize,
    pub omega: f64,
    pub gamma: f64,
    pub gamma_t: f64,
    /// |t| > 3, as registered.
    pub significant: bool,
}

/// The registered test over the company-years that qualify; none with
/// fewer than ten.
pub fn score(r: &Registration, observations: &[Observation]) -> Option<Score> {
    let q: Vec<&Observation> = observations.iter().filter(|o| qualifies(r, o)).collect();
    if q.len() < 10 { return None }
    let x: Vec<Vec<f64>> = q.iter().map(|o| vec![1.0, o.roe, o.revenue_per_mw.ln()]).collect();
    let y: Vec<f64> = q.iter().map(|o| o.roe_next).collect();
    let fit = stats::regression::least_squares(&x, &y, 0.0)?;
    Some(Score { n: q.len(), omega: fit.coefficients[1], gamma: fit.coefficients[2], gamma_t: fit.t_stats[2], significant: fit.t_stats[2].abs() > 3.0 })
}

/// Roundaboutness: how far up the structure of production a company has
/// committed itself, and at what rate, as Austrian capital theory reads
/// the buildout.
///
/// Böhm-Bawerk (Capital and Interest, vol. II, The Positive Theory of
/// Capital, 1889): capital is production carried out over time, by
/// roundabout methods (Produktionsumwege), more productive the longer the
/// period of production, and interest the price of that time. Hayek
/// (Prices and Production, 1931; The Pure Theory of Capital, 1941): credit
/// cheaper than savings warrant lengthens the structure beyond what can be
/// completed; when the rate rises the longest projects are the first to
/// fail. Lachmann (Capital and Its Structure, 1956): capital goods are
/// complements in a plan (GPUs, shells, power, contracts), not a fund.
/// Garrison (Time and Money, 2001) puts the structure in modern macro;
/// Hicks (Capital and Time, 1973) gives a neo-Austrian version. Against:
/// Knight's critique (in Econometrica, 1934-36, with Hayek) that no
/// average period of production can be measured; and the Cambridge
/// capital controversy. Here the period is measured stage by stage where a
/// company states them (examples/period_of_production: CoreWeave, contract
/// to energize about six quarters, capex to megawatts about two, megawatts
/// to revenue one or two).
pub static ROUNDABOUTNESS: Registration = Registration {
    id: "roundaboutness-rate-roe",
    registered: d(2026, 12, 23),
    hypothesis: "A company committed far up the structure of production, at a high rate, earns less next year than \
                 its present return foretells: Hayek's reading of Böhm-Bawerk, the long projects the first to fail \
                 as the rate rises (γ3 < 0). The thesis's counter: the demand is real, the structure completes, and \
                 roundaboutness itself pays (γ1 > 0). Both are registered; the data decides.",
    model: "ROE(t+1) = a + ω ROE(t) + γ1 ln(1 + R)(t) + γ2 r(t) + γ3 ln(1 + R)(t)·r(t) + e, by ordinary least squares; \
            R = commitments not yet producing (leases not yet commenced, unconditional purchase and supply obligations, \
            as the notes state them) over the last four quarters' revenue; r = the last four quarters' interest expense \
            over debt at the end; ROE = net income over average equity, capped at ±1. Each γ at |t| > 3.",
    rules: &[
        "A company-year: a fiscal year, at its 10-K; one a company a year (amended the same day, 23 December 2026, before \
         any outcome or score: the first wording let each 10-Q's four quarters count, overlapping windows that would have \
         overstated t).",
        "R from the notes' own schedules as the element reader reads their pages, dimensioned totals included (EDGAR's \
         company-facts API leaves dimensioned facts out: Oracle's leases not yet commenced, NVIDIA's schedule's categories), \
         at the fiscal year's end.",
        "Interest, debt, revenue, net income and equity as first filed in that 10-K.",
        "ROE on average equity (the year's start and end), capped at ±1, not dropped; average equity positive (amended the \
         same day: a negative book makes ROE meaningless).",
        "Revenue in US dollars; debt positive.",
        "Scored only on outcomes (the next fiscal year) ending after the registration date.",
        "Scored once twenty company-years qualify; none before.",
    ],
    horizon: "Each company's next fiscal year as filed, from the 10-Ks of 2027 on; first scorable when twenty qualify.",
};

/// A company recorded at the roundaboutness registration: its four
/// quarters to `end`, its outcome still to come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecordedStructure {
    pub ticker: &'static str,
    pub end: NaiveDate,
    /// R: commitments not yet producing over a year's revenue.
    pub roundaboutness: f64,
    /// r: a year's interest over debt at the end.
    pub rate: f64,
    /// ROE on average equity, capped at ±1.
    pub roe: f64,
}

/// Recorded under the rules: each company's latest fiscal year (ending
/// after 23 December 2025), at its 10-K, its notes' schedules read in full.
/// Empty until they are: the first records (NVIDIA's and Oracle's four
/// quarters to their autumn 2026 10-Qs: R 1.43 and 4.18) were taken under
/// the first wording, quarterly, and cleared by the same-day amendment.
/// A record taken later is no less clean: its year is past, its outcome
/// not yet come. (perl/roundabout_rs.pl screens the concept facts for a
/// lower bound of R; it misses dimensioned commitments, so it isn't the
/// record.) Each with what it's read from: R's commitments from the 10-K's
/// note pages; revenue, net income, equity, interest and debt as first
/// filed in that 10-K (company facts: none of them dimensioned).
pub static RECORDED_STRUCTURE: &[RecordedStructure] = &[
    // Alphabet, 2025: leases not yet commenced $5.8bn current + $52.7bn
    // noncurrent (Leases - Narrative; the $9.9bn prepaid for finance leases
    // not yet commenced left out, paid), guaranteed purchase commitment
    // $7.7bn (Commitments and Contingencies), over revenue $402.8bn;
    // interest $736m over debt $49.1bn; net income $132.2bn over average
    // equity $370.2bn.
    RecordedStructure { ticker: "GOOGL", end: d(2025, 12, 31), roundaboutness: 0.1644, rate: 0.0150, roe: 0.3571 },
    // Amazon, 2025: other commitments $18.9bn (Principal Contractual
    // Commitments Excluding Open Orders: its other rows, debt and leases,
    // on the balance sheet), over revenue $716.9bn; interest $2,274m over
    // debt $68.8bn; net income $77.7bn over average equity $348.6bn.
    RecordedStructure { ticker: "AMZN", end: d(2025, 12, 31), roundaboutness: 0.0263, rate: 0.0330, roe: 0.2228 },
    // Meta, 2025: contractual commitments $131.0bn (Contractual
    // Commitments, by year, $17.9bn after 2030: not its 30-year leases) and
    // leases not yet commenced $103.8bn (Leases - Narrative; tagged as a
    // purchase obligation, labeled a lease, $12.3bn a year before), over
    // revenue $201.0bn; interest $1,165m over debt $58.7bn; net income
    // $60.5bn over average equity $199.9bn.
    RecordedStructure { ticker: "META", end: d(2025, 12, 31), roundaboutness: 1.1682, rate: 0.0198, roe: 0.3025 },
    // Microsoft, fiscal 2026: leases not yet commenced, primarily data
    // centers, $329.1bn, 1 to 20 years (Leases - Additional Information;
    // its purchase obligations are in its MD&A, not its notes: R a lower
    // bound), over revenue $331.8bn; interest $3,051m (with its finance
    // leases') over debt $40.3bn; net income $133.7bn over average equity
    // $393.0bn.
    RecordedStructure { ticker: "MSFT", end: d(2026, 6, 30), roundaboutness: 0.9919, rate: 0.0757, roe: 0.3402 },
    // NVIDIA, fiscal 2026: supply and capacity $95.2bn, multi-year cloud
    // service agreements $27.0bn, investment commitments $11.4bn, other
    // $3.4bn (Commitments and Contingencies - Narrative), leases not yet
    // commenced $22.7bn (Leases - Narrative), over revenue $215.9bn;
    // interest $259m over debt $8.5bn; net income $120.1bn over average
    // equity $118.3bn (ROE 1.02, capped).
    RecordedStructure { ticker: "NVDA", end: d(2026, 1, 25), roundaboutness: 0.7397, rate: 0.0306, roe: 1.0 },
    // Oracle, fiscal 2026: additional operating leases not yet commenced
    // $260bn, 15 to 19 years (Leases, Other Commitments and Certain
    // Contingencies Narrative), unconditional purchase obligations $13.3bn
    // (its schedule), over revenue $67.4bn; interest $4,599m over debt
    // $130.1bn; net income $17.1bn over average equity $31.5bn. It also
    // guarantees $3.3bn of a lessor's borrowing (not a commitment of its
    // own, left out).
    RecordedStructure { ticker: "ORCL", end: d(2026, 5, 31), roundaboutness: 4.0574, rate: 0.0353, roe: 0.5429 },
];

/// A scorable company-year under the roundaboutness registration.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureObservation {
    pub ticker: String,
    pub end: NaiveDate,
    pub roundaboutness: f64,
    pub rate: f64,
    pub roe: f64,
    pub roe_next: f64,
    pub outcome_end: NaiveDate,
}

/// The roundaboutness test's result: each γ and its t.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureScore {
    pub n: usize,
    pub gammas: [f64; 3],
    pub t: [f64; 3],
}

/// The registered roundaboutness test over the company-years that qualify
/// (outcomes after registration, ROE capped); none with fewer than twenty.
pub fn score_structure(r: &Registration, observations: &[StructureObservation]) -> Option<StructureScore> {
    let cap = |x: f64| x.clamp(-1.0, 1.0);
    let q: Vec<&StructureObservation> = observations.iter().filter(|o| o.outcome_end > r.registered && o.rate.is_finite() && o.roundaboutness >= 0.0).collect();
    if q.len() < 20 { return None }
    let x: Vec<Vec<f64>> = q.iter().map(|o| { let l = (1.0 + o.roundaboutness).ln(); vec![1.0, cap(o.roe), l, o.rate, l * o.rate] }).collect();
    let y: Vec<f64> = q.iter().map(|o| cap(o.roe_next)).collect();
    let fit = stats::regression::least_squares(&x, &y, 0.0)?;
    Some(StructureScore { n: q.len(), gammas: [fit.coefficients[2], fit.coefficients[3], fit.coefficients[4]], t: [fit.t_stats[2], fit.t_stats[3], fit.t_stats[4]] })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The roundaboutness test scores nothing before twenty outcomes after
    /// its registration; what it recorded is in its rules.
    #[test]
    fn roundaboutness_waits_for_twenty() {
        let r = &ROUNDABOUTNESS;
        let obs = |n: usize| (0..n).map(|i| StructureObservation {
            ticker: "X".into(), end: d(2027, 6, 30), roundaboutness: 0.5 + i as f64 * 0.2, rate: 0.02 + (i % 5) as f64 * 0.01,
            roe: 0.1 + (i % 7) as f64 * 0.03, roe_next: 0.12 + (i % 4) as f64 * 0.02 + i as f64 * 0.001, outcome_end: d(2028, 6, 30),
        }).collect::<Vec<_>>();
        assert_eq!(score_structure(r, &obs(19)), None);
        assert_eq!(score_structure(r, &obs(25)).map(|s| s.n), Some(25));
        for x in RECORDED_STRUCTURE { assert!(x.roe.abs() <= 1.0 && x.rate > 0.0 && x.roundaboutness > 0.0, "{x:?}") }
    }

    fn o(t: &str, end: NaiveDate, roe: f64, per_mw: f64, next: f64) -> Observation {
        Observation { ticker: t.into(), power_year_end: end, roe, revenue_per_mw: per_mw, roe_next: next, outcome_year_end: end + chrono::Duration::days(365) }
    }

    /// Only outcomes after the registration count, and none until ten do;
    /// what's recorded is all from before it, in the rules.
    #[test]
    fn scored_only_after_registration() {
        let r = &REVENUE_PER_MW;
        let before: Vec<_> = (0..20).map(|i| o("X", d(2024, 12, 31), 0.1 + i as f64 * 0.01, 1e8, 0.2)).collect();
        assert_eq!(score(r, &before), None);
        let after: Vec<_> = (0..12).map(|i| o("X", d(2026, 12, 31), 0.1 + i as f64 * 0.02, 1e7 * (1.0 + i as f64), 0.1 + i as f64 * 0.03 + (i % 3) as f64 * 0.01)).collect();
        assert_eq!(score(r, &after[..9]), None);
        assert_eq!(score(r, &after).map(|s| s.n), Some(12));
        for x in RECORDED {
            assert!(x.power_year_end + chrono::Duration::days(365) > r.registered, "{x:?}");
            assert!(x.roe.abs() <= 1.0 && SCOPES.contains(&x.scope), "{x:?}");
        }
    }
}

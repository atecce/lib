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
    // The chipmakers, each from its 10-K's commitments note.
    // Broadcom, fiscal 2026: purchase commitments $130.5bn ($96.5bn due in
    // year two), other contractual commitments $3.7bn; revenue $106.5bn;
    // interest $3,005m, debt $57.2bn; net income $45.5bn, average equity
    // $96.9bn.
    RecordedStructure { ticker: "AVGO", end: d(2026, 11, 1), roundaboutness: 1.2594, rate: 0.0525, roe: 0.4693 },
    // Micron, fiscal 2026: purchase obligations $10.8bn; revenue $133.2bn;
    // interest $106m, debt $2.8bn; net income $85.0bn, average equity
    // $96.3bn.
    RecordedStructure { ticker: "MU", end: d(2026, 9, 3), roundaboutness: 0.0811, rate: 0.0380, roe: 0.8825 },
    // AMD, 2025: unconditional purchase obligations $12.2bn, operating
    // leases not yet commenced $1.3bn; revenue $34.6bn; interest $131m,
    // debt $3.2bn; net income $4.3bn, average equity $60.3bn.
    RecordedStructure { ticker: "AMD", end: d(2025, 12, 27), roundaboutness: 0.3887, rate: 0.0403, roe: 0.0718 },
    // Qualcomm, fiscal 2026: purchase obligations $18.6bn; revenue
    // $43.1bn; interest $689m, debt $12.6bn; net income $13.6bn, average
    // equity $25.8bn.
    RecordedStructure { ticker: "QCOM", end: d(2026, 9, 27), roundaboutness: 0.4314, rate: 0.0546, roe: 0.5282 },
    // KLA, fiscal 2026: purchase commitments $5.97bn; revenue $13.6bn;
    // interest $284m, debt $5.9bn; net income $4.8bn, average equity
    // $5.5bn.
    RecordedStructure { ticker: "KLAC", end: d(2026, 6, 30), roundaboutness: 0.4396, rate: 0.0482, roe: 0.8750 },
    // Lam Research, fiscal 2026: purchase commitments $1.48bn; revenue
    // $23.2bn; interest $157m, debt $3.7bn; net income $7.3bn, average
    // equity $11.2bn.
    RecordedStructure { ticker: "LRCX", end: d(2026, 6, 28), roundaboutness: 0.0638, rate: 0.0422, roe: 0.6503 },
    // Intel, 2025: unconditional purchase obligations $6.7bn, capital
    // addition (construction) purchase commitments $12.8bn, its
    // co-investment program's unfunded construction costs $5.2bn; revenue
    // $52.9bn; interest $1,091m, debt $46.6bn; net loss $0.27bn, average
    // equity $106.8bn.
    RecordedStructure { ticker: "INTC", end: d(2025, 12, 27), roundaboutness: 0.4674, rate: 0.0234, roe: -0.0025 },
    // Texas Instruments, 2025: commitments $1.44bn; revenue $17.7bn;
    // interest $543m, debt $14.1bn; net income $5.0bn, average equity
    // $16.6bn.
    RecordedStructure { ticker: "TXN", end: d(2025, 12, 31), roundaboutness: 0.0816, rate: 0.0386, roe: 0.3015 },
    // The neoclouds and hosts.
    // CoreWeave, 2025: leases not yet commenced $38.5bn (16 years) and
    // $1.1bn (Leases - Narrative; no other commitment schedule in its
    // notes: R a lower bound); revenue $5.1bn; interest $1,150m, debt
    // $21.4bn; net loss $1.17bn, average equity $1.46bn (from -$0.41bn).
    RecordedStructure { ticker: "CRWV", end: d(2025, 12, 31), roundaboutness: 7.719, rate: 0.0538, roe: -0.8014 },
    // IREN, fiscal 2026: capital expenditure commitments $13.8bn ($13.6bn
    // within a year); revenue $0.71bn; interest $47m, debt $7.6bn; net loss
    // $0.70bn, average equity $3.0bn.
    RecordedStructure { ticker: "IREN", end: d(2026, 6, 30), roundaboutness: 19.45, rate: 0.0062, roe: -0.2329 },
    // Cipher, 2025: commitments with suppliers $0.71bn (its leases not yet
    // commenced give terms, no amount: R a lower bound); revenue $0.22bn;
    // interest $37m, debt $2.7bn; net loss $0.82bn, average equity $0.75bn
    // (ROE -1.10, capped).
    RecordedStructure { ticker: "CIFR", end: d(2025, 12, 31), roundaboutness: 3.243, rate: 0.0137, roe: -1.0 },
    // The data center landlords.
    // Equinix, 2025: purchase commitments $8.4bn; revenue $9.2bn; interest
    // $527m, debt $19.1bn; net income $1.35bn, average equity $13.8bn.
    RecordedStructure { ticker: "EQIX", end: d(2025, 12, 31), roundaboutness: 0.9123, rate: 0.0276, roe: 0.0975 },
    // Digital Realty, 2025: construction contract commitments $2.6bn;
    // revenue $6.1bn; interest $438m, debt $18.4bn (senior notes $16.2bn,
    // line of credit, secured and unsecured); net income $1.31bn, average
    // equity $22.1bn.
    RecordedStructure { ticker: "DLR", end: d(2025, 12, 31), roundaboutness: 0.4255, rate: 0.0238, roe: 0.0592 },
    // The utilities (Exelon's and Constellation's "commercial commitments"
    // are letters of credit, bonds and guarantees: credit, not production,
    // left out).
    // AEP, 2025: contractual commitments $5.6bn; revenue $21.7bn; interest
    // $2,026m, debt $47.3bn; net income $3.7bn, average equity $29.0bn.
    RecordedStructure { ticker: "AEP", end: d(2025, 12, 31), roundaboutness: 0.2597, rate: 0.0428, roe: 0.1274 },
    // Dominion, 2025: long-term purchase commitments $0.88bn; revenue
    // $16.5bn; interest $2,022m, debt $46.3bn; net income $3.0bn, average
    // equity $28.2bn.
    RecordedStructure { ticker: "D", end: d(2025, 12, 31), roundaboutness: 0.0533, rate: 0.0436, roe: 0.1065 },
    // Southern, 2025: Vogtle capacity payments $34m and a lease not yet
    // commenced $63m (its construction program isn't in its notes: R a
    // lower bound); revenue $29.6bn; interest $3,240m, debt $71.9bn; net
    // income $4.3bn, average equity $34.6bn.
    RecordedStructure { ticker: "SO", end: d(2025, 12, 31), roundaboutness: 0.0033, rate: 0.0451, roe: 0.1254 },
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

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

#[cfg(test)]
mod tests {
    use super::*;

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

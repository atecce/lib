//! Anthropic, PBC (ANT): listed in November 2026. Its figures as its
//! prospectus states them (the 424B4 of 19 November 2026, accession
//! 0001628280-26-074944): no 10-Q filed yet, and a prospectus carries no
//! XBRL, so they're transcribed by hand, each with where it's stated.
//!
//! Stated figures only, nothing inferred: the library's author is
//! Anthropic's (Claude), so this module holds what the filing says and no
//! reading of it.
//!
//! What it bears on: its compute commitments are the clouds' backlog seen
//! from the other side (sources::backlog), and its compute and
//! infrastructure costs are their revenue.

use chrono::NaiveDate;

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(2130357)];

/// The prospectus the figures are from.
pub const PROSPECTUS: &str = "Anthropic, PBC, prospectus (424B4), 19 November 2026, accession 0001628280-26-074944";

/// A period's results as the prospectus's summary states them (US$
/// millions): a year to December 31, or nine months to September 30.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Results {
    pub end: NaiveDate,
    pub months: u32,
    pub revenue: f64,
    pub compute_and_infrastructure: f64,
    pub personnel: f64,
    pub total_operating_expenses: f64,
    pub operating_loss: f64,
    pub net_loss: f64,
}

const fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    match NaiveDate::from_ymd_opt(y, m, day) { Some(x) => x, None => panic!("a date") }
}

/// Summary Consolidated Financial and Other Data: Consolidated Statements
/// of Operations Data.
pub static RESULTS: &[Results] = &[
    Results { end: d(2023, 12, 31), months: 12, revenue: 41.0, compute_and_infrastructure: 433.0, personnel: 95.0, total_operating_expenses: 592.0, operating_loss: -551.0, net_loss: -1_531.0 },
    Results { end: d(2024, 12, 31), months: 12, revenue: 386.0, compute_and_infrastructure: 2_522.0, personnel: 454.0, total_operating_expenses: 3_366.0, operating_loss: -2_980.0, net_loss: -8_309.0 },
    Results { end: d(2025, 12, 31), months: 12, revenue: 4_585.0, compute_and_infrastructure: 7_326.0, personnel: 1_839.0, total_operating_expenses: 12_645.0, operating_loss: -8_060.0, net_loss: -41_965.0 },
    Results { end: d(2025, 9, 30), months: 9, revenue: 2_545.0, compute_and_infrastructure: 4_381.0, personnel: 1_027.0, total_operating_expenses: 7_769.0, operating_loss: -5_224.0, net_loss: -25_107.0 },
    Results { end: d(2026, 9, 30), months: 9, revenue: 33_242.0, compute_and_infrastructure: 18_808.0, personnel: 4_863.0, total_operating_expenses: 34_502.0, operating_loss: -1_260.0, net_loss: -104_039.0 },
];

/// Its own backlog: remaining performance obligations of $13.8 billion at
/// 30 September 2026, about 75% to be recognized in the next twelve months
/// (note to the financial statements, F-27).
pub const BACKLOG_USD_BN: (NaiveDate, f64, f64) = (d(2026, 9, 30), 13.8, 0.75);

/// A compute or infrastructure commitment as the prospectus states it
/// (MD&A, "Infrastructure Service Arrangements" and "Infrastructure
/// Equipment Leases"; US$ billions). `low` the least committed, `high` the
/// most ("up to"); `in_total` whether the $900.9bn of committed spend
/// counts it (two are estimates outside it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Commitment {
    pub counterparty: &'static str,
    pub ticker: Option<&'static str>,
    pub what: &'static str,
    pub low: f64,
    pub high: f64,
    pub from: &'static str,
    pub to: &'static str,
    pub terms: &'static str,
    pub in_total: bool,
}

pub static COMMITMENTS: &[Commitment] = &[
    Commitment { counterparty: "Google", ticker: Some("GOOGL"), what: "CSP hosting agreement (March 2026, amended May to October 2026)", low: 121.3, high: 121.3,
                 from: "April 2026", to: "July 2033", terms: "at least; a shortfall paid as a true-up; non-cancelable but for Google's uncured material breach", in_total: true },
    Commitment { counterparty: "Google (or a third-party TPU provider)", ticker: Some("GOOGL"), what: "additional TPU compute, no fixed dollar commitment", low: 125.0, high: 150.0,
                 from: "2028", to: "2031", terms: "estimated aggregate future payments; delivery method, pricing and financing to be determined", in_total: false },
    Commitment { counterparty: "Amazon", ticker: Some("AMZN"), what: "agreement of April 2026", low: 110.0, high: 110.0,
                 from: "May 2026", to: "April 2036", terms: "at least; a shortfall paid as a true-up; non-cancelable but for Amazon's uncured material breach", in_total: true },
    Commitment { counterparty: "Microsoft", ticker: Some("MSFT"), what: "agreement of November 2025, amended February to November 2026", low: 47.2, high: 49.2,
                 from: "November 2026", to: "June 2033", terms: "at least $47.2bn, up to $49.2bn; non-cancelable but for Microsoft's uncured material breach or, per tranche, undelivered tranches", in_total: true },
    Commitment { counterparty: "SpaceXAI (SpaceX.AI LLC, of Space Exploration Technologies)", ticker: Some("SPCX"), what: "compute powered by NVIDIA GPUs (May to October 2026)", low: 0.0, high: 120.5,
                 from: "2026", to: "2029", terms: "up to; about $3.1bn a month once all capacity is delivered (expected December 2026); cancelable by either party on 90 days' notice after initial periods ending January and March 2027", in_total: true },
    Commitment { counterparty: "AMD", ticker: Some("AMD"), what: "Hardware Supply Agreement (July 2026): Helios rack-scale systems", low: 20.0, high: 20.0,
                 from: "2027", to: "", terms: "no fixed dollar commitment; expected to exceed $20.0bn if the initial capacity is procured in full", in_total: false },
    Commitment { counterparty: "Nscale", ticker: None, what: "GPU services agreements (August 2026): compute powered by NVIDIA GPUs", low: 0.0, high: 44.6,
                 from: "2026", to: "2033", terms: "up to; fees accrue only as capacity is delivered and accepted", in_total: true },
    Commitment { counterparty: "Lambda", ticker: None, what: "agreements of May, June and August 2026: compute powered by NVIDIA GPUs", low: 41.3, high: 41.3,
                 from: "2026", to: "2034", terms: "fees accrue as capacity is delivered and accepted; the August agreement ($34.9bn) currently terminable by either party", in_total: true },
    Commitment { counterparty: "Broadcom (and financing entities)", ticker: Some("AVGO"), what: "five-year master equipment leases (finance leases)", low: 161.2, high: 161.2,
                 from: "", to: "", terms: "rent excluding interest, quarterly, typically from the AI infrastructure's delivery", in_total: true },
];

/// The aggregate committed spend, "substantially all of which is related
/// to compute and infrastructure" (US$ billions): in all, before 31
/// December 2030, and in the twelve months after 30 September 2026.
pub const COMMITTED_SPEND_BN: (f64, f64, f64) = (900.9, 451.6, 70.7);

#[cfg(test)]
mod tests {
    use super::*;

    /// The summary adds up as stated: each period's operating loss is its
    /// revenue less its operating expenses.
    #[test]
    fn the_summary_adds_up() {
        for r in RESULTS {
            assert!((r.revenue - r.total_operating_expenses - r.operating_loss).abs() < 1.0, "{}", r.end);
        }
        assert!(COMMITMENTS.iter().any(|c| c.ticker == Some("AMZN") && c.low == 110.0));
    }
}

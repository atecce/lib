//! The clouds, side by side: each provider's cloud segment as it reports
//! it (AWS; Microsoft's Intelligent Cloud, and Agents and Infra since its
//! reorganization of September 2026, a different and larger segment, kept
//! apart; Google Cloud; Oracle's cloud infrastructure, an offering it
//! breaks out since fiscal 2026) a quarter at a time, and each company's
//! capital expenditure a quarter at a time: where the money for the
//! megawatts goes (equities::energy).
//!
//! Filings give a year's fourth quarter only inside the year (a 10-K's
//! twelve months) and cash flows only as the year to date; here, each
//! quarter on its own: the fourth the year less the three before it, a
//! quarter's capex its year to date less the one before.

use chrono::NaiveDate;

use crate::companies::{amzn, googl, msft, orcl};
use crate::Period;

/// A quarter of a cloud segment (dollars): what it reported, or worked
/// out from its year where the quarter isn't filed on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quarter {
    pub end: NaiveDate,
    pub revenue: Option<f64>,
    pub operating_income: Option<f64>,
}

/// A provider's cloud, as its segment is named.
#[derive(Clone, Debug, PartialEq)]
pub struct Cloud {
    pub ticker: &'static str,
    pub segment: &'static str,
    pub quarters: Vec<Quarter>,
}

/// A company's capital expenditure (purchases of property and equipment),
/// each quarter, in dollars spent (positive).
#[derive(Clone, Debug, PartialEq)]
pub struct Capex {
    pub ticker: &'static str,
    pub quarters: Vec<(NaiveDate, f64)>,
}

fn months(p: Period) -> u32 {
    match p { Period::ThreeMonths => 3, Period::SixMonths => 6, Period::NineMonths => 9, Period::TwelveMonths => 12, Period::PointInTime => 0 }
}

/// Whether `a` is about `n` quarters before `b` (quarter ends vary by a
/// few days: 52-week years, months' lengths).
fn quarters_before(a: NaiveDate, b: NaiveDate, n: i64) -> bool {
    let days = (b - a).num_days();
    (days - 91 * n).abs() <= 8 * n.max(1)
}

/// Quarters from reported periods (each a three months' or a year's):
/// the three months as reported, and each year's fourth quarter as the
/// year less the three quarters before it, where all three are there.
/// Oldest first.
pub fn quarterly(rows: &[(NaiveDate, Period, Option<f64>)]) -> Vec<(NaiveDate, Option<f64>)> {
    let threes: Vec<(NaiveDate, Option<f64>)> = rows.iter().filter(|r| months(r.1) == 3).map(|r| (r.0, r.2)).collect();
    let mut out = threes.clone();
    for &(end, _, year) in rows.iter().filter(|r| months(r.1) == 12) {
        if threes.iter().any(|q| q.0 == end) { continue }
        let before: Vec<Option<f64>> = (1..=3).map(|n| threes.iter().find(|q| quarters_before(q.0, end, n)).and_then(|q| q.1)).collect();
        let q4 = match (year, before.iter().all(|b| b.is_some())) {
            (Some(y), true) => Some(y - before.iter().map(|b| b.unwrap()).sum::<f64>()),
            _ => None,
        };
        out.push((end, q4));
    }
    out.sort_by_key(|q| q.0);
    out
}

/// Quarters from year-to-date periods (three, six, nine, twelve months):
/// each the year to date less the one a quarter before. Oldest first.
pub fn quarters_of_ytd(rows: &[(NaiveDate, Period, f64)]) -> Vec<(NaiveDate, f64)> {
    let mut out: Vec<(NaiveDate, f64)> = rows.iter().filter_map(|&(end, p, v)| {
        let m = months(p);
        if m == 3 { return Some((end, v)) }
        let prior = rows.iter().find(|r| months(r.1) == m - 3 && quarters_before(r.0, end, 1))?;
        Some((end, v - prior.2))
    }).collect();
    out.sort_by_key(|q| q.0);
    out.dedup_by_key(|q| q.0);
    out
}

fn cloud(ticker: &'static str, segment: &'static str, revenue: Vec<(NaiveDate, Period, Option<f64>)>, income: Vec<(NaiveDate, Period, Option<f64>)>) -> Cloud {
    let r = quarterly(&revenue);
    let i = quarterly(&income);
    let quarters = r.iter().map(|&(end, revenue)| Quarter { end, revenue, operating_income: i.iter().find(|q| q.0 == end).and_then(|q| q.1) })
        .filter(|q| q.revenue.is_some() || q.operating_income.is_some()).collect();
    Cloud { ticker, segment, quarters }
}

/// Every provider's cloud segment, a quarter at a time.
pub fn clouds() -> Vec<Cloud> {
    let aws = amzn::filed::segments();
    let ms = msft::filed::segment_revenue();
    let ms_income = msft::filed::segment_operating_income();
    let g = googl::filed::segment_operating_income();
    let g_revenue = googl::filed::segment_revenue();
    let o = orcl::filed::revenues_by_offering();
    // Microsoft's income by segment: its own page, or (since fiscal 2026)
    // beside the revenue.
    let ic_income = |d: NaiveDate| ms_income.iter().find(|s| s.date == d).and_then(|s| s.operating_income_intelligent_cloud)
        .or_else(|| ms.iter().find(|s| s.date == d).and_then(|s| s.operating_income_intelligent_cloud));
    // Google Cloud's revenue: beside its income, or on a page of its own.
    let gc_revenue = |d: NaiveDate| g.iter().find(|s| s.date == d).and_then(|s| s.revenue_google_cloud)
        .or_else(|| g_revenue.iter().find(|s| s.date == d).and_then(|s| s.revenue_google_cloud));
    let mut dates: Vec<(NaiveDate, Period)> = g.iter().map(|s| (s.date, s.p)).chain(g_revenue.iter().map(|s| (s.date, s.p))).collect();
    dates.sort();
    dates.dedup();
    vec![
        cloud("AMZN", "AWS",
              aws.iter().map(|s| (s.date, s.p, s.revenue_amazon_web_services_segment)).collect(),
              aws.iter().map(|s| (s.date, s.p, s.operating_income_amazon_web_services_segment)).collect()),
        cloud("MSFT", "Intelligent Cloud",
              ms.iter().map(|s| (s.date, s.p, s.revenue_intelligent_cloud)).collect(),
              ms.iter().map(|s| (s.date, s.p, ic_income(s.date))).collect()),
        cloud("MSFT", "Agents and Infra",
              ms.iter().map(|s| (s.date, s.p, s.revenue_agents_and_infra)).collect(),
              ms.iter().map(|s| (s.date, s.p, s.operating_income_agents_and_infra)).collect()),
        cloud("GOOGL", "Google Cloud",
              dates.iter().map(|&(d, p)| (d, p, gc_revenue(d))).collect(),
              g.iter().map(|s| (s.date, s.p, s.operating_income_google_cloud)).collect()),
        cloud("ORCL", "Oracle Cloud Infrastructure",
              o.iter().map(|s| (s.date, s.p, s.revenue_cloud_infrastructure)).collect(),
              Vec::new()),
    ]
}

/// Each provider's capital expenditure, a quarter at a time.
pub fn capex() -> Vec<Capex> {
    macro_rules! of {
        ($t:literal, $m:ident) => {
            Capex { ticker: $t, quarters: quarters_of_ytd(&$m::filed::cash_flow_statements().iter()
                .filter_map(|c| { let v: Option<f64> = c.purchases_related_to_property_and_equipment_and_intangible_assets.into(); v.map(|v| (c.date, c.p, -v)) })
                .collect::<Vec<_>>()) }
        };
    }
    vec![of!("AMZN", amzn), of!("MSFT", msft), of!("GOOGL", googl), of!("ORCL", orcl)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    /// A year's fourth quarter is the year less its three; a quarter's
    /// capex its year to date less the last.
    #[test]
    fn quarters_from_years_and_years_to_date() {
        let rows = [(day(2026, 3, 31), Period::ThreeMonths, Some(10.0)), (day(2026, 6, 30), Period::ThreeMonths, Some(11.0)),
                    (day(2026, 9, 30), Period::ThreeMonths, Some(12.0)), (day(2026, 12, 31), Period::TwelveMonths, Some(46.0))];
        assert_eq!(quarterly(&rows).last(), Some(&(day(2026, 12, 31), Some(13.0))));
        let ytd = [(day(2026, 3, 31), Period::ThreeMonths, 5.0), (day(2026, 6, 30), Period::SixMonths, 12.0), (day(2026, 9, 30), Period::NineMonths, 20.0)];
        assert_eq!(quarters_of_ytd(&ytd), vec![(day(2026, 3, 31), 5.0), (day(2026, 6, 30), 7.0), (day(2026, 9, 30), 8.0)]);
    }

    /// From the filings: AWS's fourth quarter of 2025 is its year less
    /// its three ($128.72bn less 93.15); every provider has capex in 2026.
    #[test]
    fn the_providers_read() {
        let c = clouds();
        let aws = c.iter().find(|c| c.segment == "AWS").unwrap();
        let q4 = aws.quarters.iter().find(|q| q.end == day(2025, 12, 31)).unwrap();
        assert!((q4.revenue.unwrap() / 1e9 - 35.57).abs() < 0.05, "{:?}", q4);
        for x in capex() {
            assert!(x.quarters.iter().any(|q| q.0.format("%Y").to_string() == "2026" && q.1 > 0.0), "{}", x.ticker);
        }
    }
}

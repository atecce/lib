//! The software-as-a-service companies a quarter at a time, beside the
//! clouds' infrastructure lines (equities::clouds): Intuit, Twilio, Okta,
//! Cloudflare, CrowdStrike. Each quarter's revenue and its growth on the
//! year, its gross and operating margins, its stock-based compensation and
//! its free cash flow (operating cash flow less purchases of property and
//! equipment) as shares of revenue: the test of whether software sold on
//! the commodity keeps its margins as the commodity grows.
//!
//! From each company's filed statements (companies::filed_reported), the
//! income statement's quarters as filed (a fourth the year less three) and
//! the cash flow statement's years to date taken apart (clouds'
//! quarterly and quarters_of_ytd).

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::clouds::{quarterly, quarters_of_ytd};
use crate::item::Item;
use crate::Period;

/// The companies, in the order they're shown.
pub const COHORT: &[&str] = &["INTU", "TWLO", "OKTA", "NET", "CRWD"];

/// A company's quarter (dollars; shares of revenue as fractions).
#[derive(Clone, Debug, PartialEq)]
pub struct Quarter {
    pub end: NaiveDate,
    pub revenue: f64,
    /// On the quarter about a year before, where it's there.
    pub growth: Option<f64>,
    pub gross_margin: Option<f64>,
    pub operating_margin: Option<f64>,
    pub stock_compensation: Option<f64>,
    pub free_cash_flow: Option<f64>,
}

impl Quarter {
    /// Growth and free cash flow margin together (the "rule of 40").
    pub fn growth_and_free_cash_flow(&self) -> Option<f64> { Some(self.growth? + self.free_cash_flow?) }
}

/// A company's quarters, oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Company {
    pub ticker: &'static str,
    pub quarters: Vec<Quarter>,
}

/// An item's figures by period end, each period once (the latest filing's
/// where several file it), as quarters: three months and years as filed,
/// or years to date taken apart.
pub(crate) fn quarters_of(rows: &[crate::item::Reported], item: Item) -> BTreeMap<NaiveDate, f64> {
    quarters_from(rows.iter().filter(|r| r.item == item).map(|r| (r.date, r.p, r.val)))
}

/// Figures by period end and period, as quarters (quarters_of's).
pub(crate) fn quarters_from(rows: impl IntoIterator<Item = (NaiveDate, Period, f64)>) -> BTreeMap<NaiveDate, f64> {
    let mut by: BTreeMap<(NaiveDate, u8), (Period, f64)> = BTreeMap::new();
    for (date, p, val) in rows {
        let months = match p { Period::ThreeMonths => 3, Period::SixMonths => 6, Period::NineMonths => 9, Period::TwelveMonths => 12, Period::PointInTime => continue };
        by.insert((date, months), (p, val));
    }
    let to_date = by.keys().any(|k| k.1 == 6 || k.1 == 9);
    if to_date {
        let rows: Vec<(NaiveDate, Period, f64)> = by.iter().map(|(k, v)| (k.0, v.0, v.1)).collect();
        quarters_of_ytd(&rows).into_iter().collect()
    } else {
        let rows: Vec<(NaiveDate, Period, Option<f64>)> = by.iter().map(|(k, v)| (k.0, v.0, Some(v.1))).collect();
        quarterly(&rows).into_iter().filter_map(|(d, v)| v.map(|v| (d, v))).collect()
    }
}

/// A company's quarters from its filed statements.
pub fn company(ticker: &'static str) -> Option<Company> {
    let rows = crate::companies::filed_reported(ticker)?;
    let revenue = quarters_of(&rows, Item::Revenue);
    // Intuit files its cost of revenue in parts, Twilio its capex mostly
    // as software it develops (their modules add them up).
    let cost = match ticker {
        "INTU" => quarters_from(crate::companies::intu::cost_of_revenue()),
        _ => quarters_of(&rows, Item::CostOfRevenue),
    };
    let income = quarters_of(&rows, Item::OperatingIncome);
    let sbc = quarters_of(&rows, Item::StockBasedCompensationExpense);
    let cash = quarters_of(&rows, Item::NetCashProvidedByOperatingActivities);
    let capex = match ticker {
        "TWLO" => quarters_from(crate::companies::twlo::capex()),
        _ => quarters_of(&rows, Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets),
    };
    // A quarter's end a few days either side (52-week years).
    let near = |m: &BTreeMap<NaiveDate, f64>, d: NaiveDate| m.range(d - chrono::Duration::days(7)..=d + chrono::Duration::days(7)).next().map(|(_, v)| *v);
    let quarters = revenue.iter().filter(|(_, r)| **r > 0.0).map(|(&d, &r)| {
        let year_ago = revenue.range(d - chrono::Duration::days(372)..=d - chrono::Duration::days(358)).next().map(|(_, v)| *v);
        Quarter {
            end: d, revenue: r,
            growth: year_ago.filter(|&y| y > 0.0).map(|y| r / y - 1.0),
            gross_margin: near(&cost, d).map(|c| (r - c) / r),
            operating_margin: near(&income, d).map(|i| i / r),
            stock_compensation: near(&sbc, d).map(|s| s / r),
            // Purchases are filed negative or positive by filer: spent is
            // their magnitude.
            free_cash_flow: near(&cash, d).zip(near(&capex, d)).map(|(c, x)| (c - x.abs()) / r),
        }
    }).collect();
    Some(Company { ticker, quarters })
}

/// The cohort's companies.
pub fn cohort() -> Vec<Company> {
    COHORT.iter().filter_map(|t| company(t)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every company has quarters with growth and margins; Cloudflare's
    /// gross margin is a software company's (above 70%).
    #[test]
    fn the_cohort_reads() {
        let c = cohort();
        assert_eq!(c.len(), COHORT.len());
        for x in &c {
            let q = x.quarters.last().unwrap();
            assert!(q.growth.is_some() && q.gross_margin.is_some() && q.operating_margin.is_some() && q.stock_compensation.is_some() && q.free_cash_flow.is_some(), "{}: {:?}", x.ticker, q);
        }
        let net = c.iter().find(|c| c.ticker == "NET").unwrap().quarters.last().unwrap();
        assert!(net.gross_margin.unwrap() > 0.7, "{:?}", net);
    }
}

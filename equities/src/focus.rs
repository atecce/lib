//! The focus companies, one reading each: the same few figures for every
//! one of them, from its filed statements (companies::filed_reported), so
//! a gap shows (the test names every company missing one). The trailing
//! four quarters' revenue, net income, capex, buybacks and dividends; the
//! latest equity, debt and backlog (sources::backlog); and from them
//! return on equity and the share of earnings paid out.
//!
//! Anthropic (ANT) isn't here: it has filed no XBRL statements yet
//! (companies::ant, from its prospectus).

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::item::{Item, Reported};
use crate::saas::quarters_of;
use crate::Period;

/// The focus companies with filed statements.
pub const FOCUS: &[&str] = &["NVDA", "ORCL", "MSFT", "AMZN", "AAPL", "GOOGL", "AVGO", "AMD", "MU", "SNDK", "CRWV", "IREN",
                             "NET", "OKTA", "CRWD", "INTU", "TWLO", "HOOD", "SPCX"];

/// A company's reading (dollars).
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub ticker: &'static str,
    /// Its latest quarter's end.
    pub end: Option<NaiveDate>,
    /// The four quarters to `end`.
    pub revenue: Option<f64>,
    pub net_income: Option<f64>,
    pub capex: Option<f64>,
    pub buybacks: Option<f64>,
    pub dividends: Option<f64>,
    /// At the latest balance sheet.
    pub equity: Option<f64>,
    pub debt: Option<f64>,
    pub backlog: Option<f64>,
}

impl Reading {
    /// Net income over equity at the end.
    pub fn return_on_equity(&self) -> Option<f64> { Some(self.net_income? / self.equity.filter(|&e| e > 0.0)?) }
    /// Revenue per megawatt of active capacity and of average draw, where
    /// it states its power, as known now: each over the revenue of the four
    /// quarters to the power's own day (characteristics' with_power).
    pub fn revenue_per_mw(&self) -> (Option<f64>, Option<f64>) {
        let rows = crate::companies::filed_reported(self.ticker).unwrap_or_default();
        let quarters = quarters_of(&rows, Item::Revenue);
        let year_to = |end: NaiveDate| {
            // The four quarters ending about `end` (the first some 270
            // days before it; not the same quarter a year before, 365).
            let q: Vec<f64> = quarters.range(end - chrono::Duration::days(320)..=end + chrono::Duration::days(10)).map(|x| *x.1).collect();
            (q.len() == 4).then(|| q.iter().sum())
        };
        let today = chrono::Local::now().date_naive();
        let c = crate::characteristics::Characteristics::default().with_power(self.ticker, today, year_to);
        (c.revenue_per_mw_capacity, c.revenue_per_mw_drawn)
    }

    /// Interest a megawatt-hour drawn, and of active capacity, and interest
    /// over revenue in the power's year, where it states its power, as
    /// known now (characteristics' with_interest): the interest expense and
    /// revenue of the four quarters to the power's own day, or the fiscal
    /// year ending within six weeks of it where quarters aren't filed.
    pub fn interest_per_mwh(&self) -> (Option<f64>, Option<f64>, Option<f64>) {
        let rows = crate::companies::filed_reported(self.ticker).unwrap_or_default();
        let year_to = |figures: Vec<(NaiveDate, Period, f64)>| {
            let quarters = crate::saas::quarters_from(figures.iter().copied());
            let years: Vec<(NaiveDate, f64)> = figures.iter().filter(|r| r.1 == Period::TwelveMonths).map(|r| (r.0, r.2)).collect();
            move |end: NaiveDate| {
                let q: Vec<f64> = quarters.range(end - chrono::Duration::days(320)..=end + chrono::Duration::days(10)).map(|x| *x.1).collect();
                if q.len() == 4 { return Some(q.iter().sum::<f64>()) }
                years.iter().filter(|(d, _)| (*d - end).num_days().abs() <= 45).min_by_key(|(d, _)| (*d - end).num_days().abs()).map(|x| x.1)
            }
        };
        let revenue = rows.iter().filter(|r| r.item == Item::Revenue).map(|r| (r.date, r.p, r.val)).collect();
        let today = chrono::Local::now().date_naive();
        let c = crate::characteristics::Characteristics::default()
            .with_interest(self.ticker, today, year_to(revenue), year_to(crate::companies::interest_expense(self.ticker)));
        (c.interest_per_mwh_drawn, c.interest_per_mwh_capacity, c.interest_share_of_revenue)
    }

    /// Buybacks and dividends over net income.
    pub fn paid_out(&self) -> Option<f64> {
        let paid = self.buybacks.unwrap_or(0.0) + self.dividends.unwrap_or(0.0);
        Some(paid / self.net_income.filter(|&n| n > 0.0)?)
    }
}

/// The sum of the last four quarters, where they're four in a row (about
/// a year from the first's end to the last's).
fn trailing(q: &BTreeMap<NaiveDate, f64>) -> Option<(NaiveDate, f64)> {
    let last: Vec<_> = q.iter().rev().take(4).collect();
    if last.len() < 4 { return None }
    let span = (*last[0].0 - *last[3].0).num_days();
    (250..=300).contains(&span).then(|| (*last[0].0, last.iter().map(|x| x.1).sum()))
}

/// The latest balance sheet's figure for an item.
fn latest(rows: &[Reported], items: &[Item]) -> Option<(NaiveDate, f64)> {
    let mut by: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.p == Period::PointInTime && items.contains(&r.item)) { *by.entry(r.date).or_default() += r.val }
    by.into_iter().next_back()
}

/// A company's reading.
pub fn reading(ticker: &'static str) -> Reading {
    let rows = crate::companies::filed_reported(ticker).unwrap_or_default();
    // The last four quarters; where they aren't four in a row (a company
    // listed this year, SpaceX; a quarter missing), its latest year's.
    let year = |item: Item| rows.iter().filter(|r| r.item == item && r.p == Period::TwelveMonths).max_by_key(|r| r.date).map(|r| (r.date, r.val));
    let t = |item| trailing(&quarters_of(&rows, item)).or_else(|| year(item));
    let revenue = t(Item::Revenue);
    let spent = |item| t(item).map(|(_, v)| v.abs());
    Reading {
        ticker,
        end: revenue.map(|r| r.0),
        revenue: revenue.map(|r| r.1),
        net_income: t(Item::NetIncome).map(|r| r.1),
        capex: spent(Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets),
        buybacks: spent(Item::PaymentsRelatedToRepurchasesOfCommonStock),
        dividends: spent(Item::DividendsPaid),
        equity: latest(&rows, &[Item::StockholdersEquity]).map(|x| x.1),
        debt: latest(&rows, &[Item::ShortTermDebt, Item::CommercialPaper, Item::LongTermDebt, Item::DebtAndFinanceLeasesNetOfCurrentPortion]).map(|x| x.1),
        backlog: crate::sources::backlog::of(ticker).last().map(|b| b.usd),
    }
}

/// Every focus company's reading.
pub fn readings() -> Vec<Reading> { FOCUS.iter().map(|t| reading(t)).collect() }

#[cfg(test)]
mod tests {
    use super::*;

    /// From the filed figures: Oracle's interest over its drawn MWh (its
    /// notes' interest, some $500 a MWh, a few percent of revenue);
    /// Micron's, a fab's, a tenth of that; CoreWeave's over its active
    /// capacity's possible MWh, a fifth of its revenue going to interest.
    #[test]
    fn interest_per_megawatt_hour_filed() {
        let (orcl, _, orcl_share) = reading("ORCL").interest_per_mwh();
        assert!((300.0..900.0).contains(&orcl.unwrap()), "{orcl:?}");
        assert!((0.02..0.15).contains(&orcl_share.unwrap()), "{orcl_share:?}");
        let (mu, _, _) = reading("MU").interest_per_mwh();
        assert!(mu.unwrap() < orcl.unwrap() / 5.0, "{mu:?}");
        let (_, crwv, crwv_share) = reading("CRWV").interest_per_mwh();
        assert!((50.0..400.0).contains(&crwv.unwrap()), "{crwv:?}");
        assert!(crwv_share.unwrap() > 0.1, "{crwv_share:?}");
        // No power stated: none.
        assert_eq!(reading("OKTA").interest_per_mwh(), (None, None, None));
    }

    /// Every focus company has its revenue, net income, capex, equity and
    /// debt (zero where it has none, as filed); those that don't are named
    /// (and must be fixed, or excused here with the reason). Debt read
    /// wrong until each filer's elements were the item's: Oracle's notes
    /// payable, Broadcom's and Micron's debt with leases, Cloudflare's
    /// convertible notes.
    #[test]
    fn every_focus_company_reads() {
        // Excused: SpaceX listed in 2026, two 10-Qs filed; its years before
        // are in its S-1, which the reader doesn't read; its first 10-K, in
        // 2027, gives a year.
        let excused = ["SPCX"];
        let missing: Vec<String> = readings().iter().filter(|r| !excused.contains(&r.ticker)).flat_map(|r| {
            [("revenue", r.revenue), ("net income", r.net_income), ("capex", r.capex), ("equity", r.equity), ("debt", r.debt)]
                .into_iter().filter(|x| x.1.is_none()).map(|x| format!("{} {}", r.ticker, x.0)).collect::<Vec<_>>()
        }).collect();
        assert!(missing.is_empty(), "missing: {}", missing.join(", "));
    }
}

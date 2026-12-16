//! A company read from a local store (a device's SQLite): its reports as
//! stored, turned back into reported values, corrected and derived exactly
//! as the server does before it stores them (load-equities), the latest
//! report of each value chosen, and grouped into series, an item for a
//! period in a currency, as the API's Dashboard serves them. Records, for
//! uniffi: the app draws them directly, no format between.

use std::str::FromStr;

use crate::item::{Filed, Item, Reported, Source};
use crate::listing::Report;
use crate::measures::Observation;
use crate::{Currency, Issuer, Period, Ticker};

/// The stored reports of an issuer's values as reported values, with what
/// the server derives before storing (each company's corrections, nearby
/// dates merged, expenses as magnitudes, quarters from year-to-date
/// totals, bank revenue, net income, book value per share). Reports whose
/// item, period or currency this vocabulary doesn't know are left out.
pub fn reported(ticker: Ticker, issuer: Issuer, source: Source, reports: Vec<Report>) -> Vec<Reported> {
    let mut items: Vec<Reported> = reports.into_iter().filter_map(|r| Some(Reported {
        ticker,
        date: r.period_end,
        p: store_period(&r.period)?,
        item: Item::from_str(&r.item).ok()?,
        currency: Currency::from_str(&r.currency).ok()?,
        val: r.value,
        // The derivations only carry the filing along: its form and period
        // aren't stored with the report, and aren't needed.
        filing: Some(Filed { accession: r.accession, filed: r.filed_at, source, form: String::new(), period_end: None }),
        derived: false,
    })).collect();
    crate::company::correct(issuer, &mut items);
    crate::merge_nearby_dates(&mut items);
    crate::expenses_positive(&mut items);
    crate::derive_quarters(&mut items);
    crate::derive_bank_revenue(&mut items);
    crate::derive_net_income(&mut items);
    let mut book = crate::book_value_per_share(&items);
    items.append(&mut book);
    items
}

/// A period as the store names it (its Display): "3m", "12m", "pit".
pub fn store_period(name: &str) -> Option<Period> {
    Some(match name {
        "3m" => Period::ThreeMonths,
        "6m" => Period::SixMonths,
        "9m" => Period::NineMonths,
        "12m" => Period::TwelveMonths,
        "pit" => Period::PointInTime,
        _ => return None,
    })
}

/// `items` (a store's) with `filed` (a company's statements compiled into
/// the library: companies::<ticker>::filed_reported) first: where both
/// have an item for a period and date, the filed one, the store's
/// dropped; the store's others (cover pages' shares, items the statements
/// don't name, other years) kept.
pub fn with_filed(items: Vec<Reported>, filed: Vec<Reported>) -> Vec<Reported> {
    use std::collections::HashSet;
    let key = |it: &Reported| (it.item, it.p, it.date, it.currency);
    let covered: HashSet<_> = filed.iter().map(key).collect();
    items.into_iter().filter(|it| !covered.contains(&key(it))).chain(filed).collect()
}

/// One value per item, period, date and currency: the latest report of it
/// (the latest filing; ties to the higher accession), as the API serves.
pub fn latest(items: Vec<Reported>) -> Vec<Reported> {
    use std::collections::HashMap;
    let key = |it: &Reported| (it.item, it.p, it.date, it.currency);
    let rank = |it: &Reported| it.filing.as_ref().map(|f| (f.filed, f.accession.clone()));
    let mut chosen: HashMap<(Item, Period, chrono::NaiveDate, Currency), Reported> = HashMap::new();
    for it in items {
        match chosen.get(&key(&it)) {
            Some(old) if rank(old) >= rank(&it) => {}
            _ => { chosen.insert(key(&it), it); }
        }
    }
    chosen.into_values().collect()
}

/// An item over a period, in a currency: its values in date order, each at
/// its period's end (seconds since 1970, UTC midnight).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LocalSeries {
    /// equities' name: "Revenue", "TotalAssets".
    pub item: String,
    /// The store's: "3m", "6m", "9m", "12m", "pit".
    pub period: String,
    /// ISO 4217: "USD".
    pub currency: String,
    pub points: Vec<Observation>,
}

/// `items` (as `latest` chose them) as series: one per item, period and
/// currency asked for that has data. `wanted` are item names, `periods` the
/// store's; market fields and valuation models aren't kept locally.
pub fn series(items: &[Reported], wanted: &[String], periods: &[String]) -> Vec<LocalSeries> {
    use std::collections::BTreeMap;
    let mut by: BTreeMap<(String, String, String), Vec<Observation>> = BTreeMap::new();
    for it in items {
        let (item, period) = (it.item.to_string(), it.p.to_string());
        if !wanted.contains(&item) || !periods.contains(&period) { continue }
        let Some(midnight) = it.date.and_hms_opt(0, 0, 0) else { continue };
        by.entry((item, period, it.currency.to_string())).or_default()
            .push(Observation { time: midnight.and_utc().timestamp() as f64, value: it.val });
    }
    by.into_iter().map(|((item, period, currency), mut points)| {
        points.sort_by(|a, b| a.time.total_cmp(&b.time));
        LocalSeries { item, period, currency, points }
    }).collect()
}

/// The FRED series a company's market values need: the 10-year Treasury
/// yield (DGS10, for the cost of equity) and any of its own (an exchange
/// rate, for one reporting in another currency).
pub fn market_series_ids(issuer: Issuer) -> Vec<&'static str> {
    std::iter::once("DGS10").chain(crate::company::valuation_series(issuer).iter().copied()).collect()
}

/// A company's daily market values from what a device keeps, valued as the
/// server values them (valuation::market, as load-equities runs it): its
/// prices as stored, its reports read (`reported`, every report, not just
/// the latest: the valuation reads them in filing order), and the FRED
/// series of `market_series_ids` that came (`fred`, by id; those missing
/// are done without: no cost of equity without DGS10). The same records
/// the server stores (valuation::Market), their ratios computed from them.
pub fn market(ticker: Ticker, issuer: Issuer, prices: &[crate::store::Price], items: &[Reported],
              fred: &[(String, stats::Series)]) -> Vec<crate::valuation::Market> {
    let closes = stats::Series::new(prices.iter().map(|p| (p.date, p.close)));
    let splits = stats::Series::new(prices.iter().filter(|p| p.split_factor > 0.0 && p.split_factor != 1.0).map(|p| (p.date, p.split_factor)));
    let mut series = crate::company::SeriesById::new();
    for id in market_series_ids(issuer) {
        if let Some((_, s)) = fred.iter().find(|(i, _)| i == id) { series.insert(id, s.clone()); }
    }
    let ten_year = series.get("DGS10").cloned().unwrap_or_default();
    let valued: Vec<Reported> = crate::company::valuation_items(issuer, items, &series).into_iter().chain(items.iter().cloned()).collect();
    crate::valuation::market(ticker, &closes, &splits, &valued, &ten_year)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    /// The filed item replaces the store's for its period and date; the
    /// store's others stay.
    #[test]
    fn filed_items_come_first() {
        let it = |item, day, val| Reported {
            ticker: Ticker::new("TSLA"), date: NaiveDate::from_ymd_opt(2025, 12, day).unwrap(), p: Period::PointInTime,
            item, currency: Currency::USD, val, filing: None, derived: false,
        };
        let stored = vec![it(Item::CashAndCashEquivalents, 31, 1.0), it(Item::CashAndCashEquivalents, 30, 2.0), it(Item::Inventories, 31, 3.0)];
        let merged = with_filed(stored, vec![it(Item::CashAndCashEquivalents, 31, 9.0)]);
        let vals: Vec<f64> = merged.iter().map(|r| r.val).collect();
        assert_eq!(vals, [2.0, 3.0, 9.0]);
        // The companies' statements compiled in.
        let tsla = crate::companies::tsla::filed_reported();
        assert!(tsla.iter().any(|r| r.item == Item::CashAndCashEquivalents) && !crate::companies::aapl::filed_reported().is_empty());
    }

    fn report(item: &str, period: &str, end: (i32, u32, u32), value: f64, filed: (i32, u32, u32), accession: &str) -> Report {
        Report {
            item: item.into(), period: period.into(), period_end: NaiveDate::from_ymd_opt(end.0, end.1, end.2).unwrap(),
            currency: "USD".into(), value, filed_at: NaiveDate::from_ymd_opt(filed.0, filed.1, filed.2).unwrap(),
            accession: accession.into(),
        }
    }

    /// A year and its first three quarters: the fourth quarter derived, the
    /// restated year chosen over the original, grouped as series.
    #[test]
    fn derives_chooses_and_groups() {
        let t = Ticker::new("AAPL");
        let reports = vec![
            report("Revenue", "3m", (2025, 3, 31), 10.0, (2025, 5, 1), "q1"),
            report("Revenue", "6m", (2025, 6, 30), 21.0, (2025, 8, 1), "q2"),
            report("Revenue", "9m", (2025, 9, 30), 33.0, (2025, 11, 1), "q3"),
            report("Revenue", "12m", (2025, 12, 31), 46.0, (2026, 2, 1), "k"),
            report("Revenue", "12m", (2025, 12, 31), 47.0, (2027, 2, 1), "k2"),
        ];
        let items = latest(reported(t, Issuer::Sec(320193), Source::Edgar, reports));
        let s = series(&items, &["Revenue".into()], &["3m".into(), "12m".into()]);
        let year = s.iter().find(|s| s.period == "12m").unwrap();
        assert_eq!(year.points.iter().map(|p| p.value).collect::<Vec<_>>(), [47.0]);   // the restatement
        let quarters: Vec<f64> = s.iter().find(|s| s.period == "3m").unwrap().points.iter().map(|p| p.value).collect();
        assert_eq!(quarters.len(), 4);   // Q2, Q3 and Q4 derived from the year-to-date totals
        assert_eq!(quarters[0], 10.0);
    }
}

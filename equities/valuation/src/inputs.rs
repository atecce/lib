//! A company's inputs to the models at a date (`Company`), from its market
//! values that day and the facts its filings had reported by then: the same
//! code for the batch job (load-valuation, every listing at every
//! month-end) and the devices (one company, today), so a model values a
//! company the same way on both.

use std::collections::HashMap;

use chrono::NaiveDate;

use crate::Company;

/// A reported value, as known: the day its filing was made, the period it
/// ends, the value and its currency.
#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    pub filed: NaiveDate,
    pub period_end: NaiveDate,
    pub value: f64,
    pub currency: String,
}

/// The facts the inputs need, by item: TotalDebt and StockholdersEquity at
/// a point in time; ResearchAndDevelopment, NetIncome and
/// NetCashProvidedByOperatingActivities over twelve months. Reported, not
/// derived.
#[derive(Clone, Debug, Default)]
pub struct Facts(HashMap<String, Vec<Known>>);

/// The items and periods `Facts` keeps: (item, period as stored).
pub const ITEMS: [(&str, &str); 5] = [
    ("TotalDebt", "pit"), ("StockholdersEquity", "pit"),
    ("ResearchAndDevelopment", "12m"), ("NetIncome", "12m"), ("NetCashProvidedByOperatingActivities", "12m"),
];

impl Facts {
    /// From (item, period, fact) triples, keeping those of `ITEMS`.
    pub fn new<'a>(facts: impl IntoIterator<Item = (&'a str, &'a str, Known)>) -> Facts {
        let mut map: HashMap<String, Vec<Known>> = HashMap::new();
        for (item, period, k) in facts {
            if ITEMS.contains(&(item, period)) { map.entry(item.to_string()).or_default().push(k) }
        }
        Facts(map)
    }

    /// The mean of the last `years` fiscal years' values reported by `date`
    /// (period ends at least 300 days apart, each as first reported), in
    /// their currency; None with fewer years.
    pub fn average_annual(&self, item: &str, date: NaiveDate, years: usize) -> Option<(f64, String)> {
        let list = self.0.get(item)?;
        let mut known: Vec<&Known> = list.iter().filter(|k| k.filed <= date).collect();
        // Latest period first; within a period, the first filing of it.
        known.sort_by(|a, b| b.period_end.cmp(&a.period_end).then(a.filed.cmp(&b.filed)));
        let mut picked: Vec<&Known> = Vec::new();
        for k in known {
            if picked.last().is_none_or(|p| (p.period_end - k.period_end).num_days() >= 300 && p.currency == k.currency) {
                picked.push(k);
                if picked.len() == years { break }
            }
        }
        (picked.len() == years).then(|| (picked.iter().map(|p| p.value).sum::<f64>() / years as f64, picked[0].currency.clone()))
    }

    /// The value for the latest period reported in a filing made by `date`
    /// (the first filing of it), with its currency.
    pub fn at(&self, item: &str, date: NaiveDate) -> Option<(f64, String)> {
        let list = self.0.get(item)?;
        list.iter().filter(|k| k.filed <= date)
            .max_by(|a, b| (a.period_end, std::cmp::Reverse(a.filed)).cmp(&(b.period_end, std::cmp::Reverse(b.filed))))
            .map(|k| (k.value, k.currency.clone()))
    }
}

/// What the market said that day: market value, price-to-book, the
/// earnings yield, and the model inputs it carries (ROE, cost of equity,
/// persistence).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarketDay {
    pub market_value: f64,
    pub price_to_book: f64,
    pub earnings_yield: Option<f64>,
    pub roe: Option<f64>,
    pub cost_of_equity: Option<f64>,
    pub persistence: Option<f64>,
}

/// A company's inputs on `date`: its market day, and its facts known by
/// then. Statement figures are put in the market's currency by the ratio of
/// book value (market terms) to equity (the statements').
pub fn company(ticker: &str, industry: &str, date: NaiveDate, m: MarketDay, facts: &Facts) -> Company {
    let (debt, equity, rnd) = (facts.at("TotalDebt", date), facts.at("StockholdersEquity", date), facts.at("ResearchAndDevelopment", date));
    let leverage = match (debt, &equity) {
        (Some((d, cd)), Some((e, ce))) if cd == *ce && d + e > 0.0 => Some(d / (d + e)),
        _ => None,
    };
    let in_market_terms = |x: Option<(f64, String)>| match (x, &equity) {
        (Some((x, cx)), Some((e, ce))) if cx == *ce && *e > 0.0 => Some(x * (m.market_value / m.price_to_book) / e),
        _ => None,
    };
    let earnings_3y = in_market_terms(facts.average_annual("NetIncome", date, 3));
    let operating_cash_flow = in_market_terms(facts.average_annual("NetCashProvidedByOperatingActivities", date, 1));
    let rnd_to_book = match (rnd, equity) {
        (Some((x, cx)), Some((e, ce))) if cx == ce && e > 0.0 => Some(x / e),
        _ => None,
    };
    Company {
        ticker: ticker.to_string(), industry: industry.to_string(), market_value: m.market_value,
        book: m.market_value / m.price_to_book,
        earnings: m.earnings_yield.map(|y| y * m.market_value),
        earnings_3y, operating_cash_flow, leverage, rnd_to_book,
        roe: m.roe, cost_of_equity: m.cost_of_equity, persistence: m.persistence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate { s.parse().unwrap() }

    #[test]
    fn facts_as_known_by_a_date() {
        let k = |filed: &str, end: &str, value: f64| Known { filed: d(filed), period_end: d(end), value, currency: "USD".into() };
        let facts = Facts::new([
            ("NetIncome", "12m", k("2023-02-01", "2022-12-31", 10.0)),
            ("NetIncome", "12m", k("2024-02-01", "2023-12-31", 20.0)),
            ("NetIncome", "12m", k("2025-02-01", "2024-12-31", 30.0)),
            // A later filing restating 2023: the first filing of it stands.
            ("NetIncome", "12m", k("2025-02-01", "2023-12-31", 99.0)),
            ("NetIncome", "3m", k("2025-05-01", "2025-03-31", 5.0)),
        ]);
        assert_eq!(facts.average_annual("NetIncome", d("2025-03-01"), 3), Some((20.0, "USD".into())));
        assert_eq!(facts.average_annual("NetIncome", d("2024-03-01"), 3), None);
        assert_eq!(facts.at("NetIncome", d("2024-06-01")), Some((20.0, "USD".into())));
    }
}

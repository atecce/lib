//! The valuation models (the `valuation` crate, MODELS.md) for the apps,
//! through uniffi: which models there are, and each company of a panel
//! valued by one of them, fitted on the others, exactly as the server's
//! store-valuation values them (the same folds), so the phone can value a
//! panel it was sent, or one with an assumption changed, itself.

/// A model, for a menu.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ValuationModel {
    /// Its key: "fitted", "industry_pb", ...
    pub name: String,
    /// What it is, in a line.
    pub description: String,
}

/// One company at a date: what the models value it from. The fields of
/// `valuation::Company`.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ValuationInputs {
    pub ticker: String,
    /// The first two digits of its SIC code.
    pub industry: String,
    /// Its market value, in its listing's currency.
    pub market_value: f64,
    /// Shareholders' equity, as of the latest report filed by the date.
    pub book: f64,
    /// Net income over the last four quarters.
    pub earnings: Option<f64>,
    /// Net income averaged over the last three fiscal years.
    pub earnings_3y: Option<f64>,
    /// Cash from operations over the last fiscal year.
    pub operating_cash_flow: Option<f64>,
    /// Debt over debt plus equity.
    pub leverage: Option<f64>,
    /// R&D over the last year, over book value.
    pub rnd_to_book: Option<f64>,
    /// Return on equity over the last four quarters.
    pub roe: Option<f64>,
    /// Ohlson's: the cost of equity, and the persistence of excess returns.
    pub cost_of_equity: Option<f64>,
    pub persistence: Option<f64>,
}

impl From<ValuationInputs> for valuation::Company {
    fn from(c: ValuationInputs) -> Self {
        valuation::Company {
            ticker: c.ticker, industry: c.industry, market_value: c.market_value, book: c.book,
            earnings: c.earnings, earnings_3y: c.earnings_3y, operating_cash_flow: c.operating_cash_flow,
            leverage: c.leverage, rnd_to_book: c.rnd_to_book, roe: c.roe,
            cost_of_equity: c.cost_of_equity, persistence: c.persistence,
        }
    }
}

/// The models, in the order the server lists them.
#[uniffi::export]
pub fn valuation_models() -> Vec<ValuationModel> {
    valuation::models::all().iter()
        .map(|m| ValuationModel { name: m.name().to_string(), description: m.description().to_string() })
        .collect()
}

/// Each company of `panel` (one date's) valued by `model`, fitted on the
/// companies outside its fold: in `panel`'s order, None where the model
/// can't value it, or for a model there is no such name.
#[uniffi::export]
pub fn model_values(model: String, panel: Vec<ValuationInputs>) -> Vec<Option<f64>> {
    let Some(m) = valuation::models::all().into_iter().find(|m| m.name() == model) else {
        return vec![None; panel.len()];
    };
    let companies: Vec<valuation::Company> = panel.into_iter().map(Into::into).collect();
    valuation::cross_validate(&[m], &companies, valuation::FOLDS).pop().unwrap_or_default()
}

/// One model's market values of a company, by its name.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ModelSeries {
    pub name: String,
    pub points: Vec<crate::measures::Observation>,
}

/// How well a model values one company: its typical error against the
/// market, exp(mean |log(model / market)|) (1.11: off by 11% in a typical
/// month), its bias (mean log(model / market); below zero, under the
/// market), over `months` month-ends.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ModelFit {
    pub name: String,
    pub typical: f64,
    pub bias: f64,
    pub months: u32,
}

/// The models ranked for one company, best first (MODELS.md, "Per
/// company"): each scored against `market` (its market value, any dates)
/// on the dates every model values it, so each is judged on the same
/// months. With fewer than a year of such dates (a model that can't value
/// it often: a price-to-earnings through losses), each on its own dates.
/// A model with no dates it can be scored on is left out.
#[uniffi::export]
pub fn rank_models(market: Vec<crate::measures::Observation>, models: Vec<ModelSeries>) -> Vec<ModelFit> {
    use std::collections::{HashMap, HashSet};
    let at: HashMap<i64, f64> = market.iter().filter(|o| o.value > 0.0).map(|o| (o.time as i64, o.value)).collect();
    let scored: Vec<(String, HashMap<i64, f64>)> = models.into_iter().map(|m| {
        let errors = m.points.iter()
            .filter(|o| o.value > 0.0)
            .filter_map(|o| Some((o.time as i64, (o.value / at.get(&(o.time as i64))?).ln())))
            .collect();
        (m.name, errors)
    }).filter(|(_, e): &(String, HashMap<i64, f64>)| !e.is_empty()).collect();
    let common: HashSet<i64> = scored.first().map(|(_, e)| {
        e.keys().copied().filter(|t| scored.iter().all(|(_, other)| other.contains_key(t))).collect()
    }).unwrap_or_default();
    let mut fits: Vec<ModelFit> = scored.into_iter().map(|(name, errors)| {
        let used: Vec<f64> = if common.len() >= 12 {
            errors.iter().filter(|(t, _)| common.contains(t)).map(|(_, e)| *e).collect()
        } else {
            errors.values().copied().collect()
        };
        let n = used.len() as f64;
        ModelFit {
            name,
            typical: (used.iter().map(|e| e.abs()).sum::<f64>() / n).exp(),
            bias: used.iter().sum::<f64>() / n,
            months: used.len() as u32,
        }
    }).collect();
    fits.sort_by(|a, b| a.typical.total_cmp(&b.typical));
    fits
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ranked on the dates both value: the close model first, and the
    /// one-off date only one model has doesn't count.
    #[test]
    fn ranks_on_common_months() {
        use crate::measures::Observation;
        let day = |d: i64| (d * 86_400) as f64;
        let market: Vec<Observation> = (0..24).map(|d| Observation { time: day(d), value: 100.0 }).collect();
        let close = ModelSeries { name: "close".into(), points: (0..24).map(|d| Observation { time: day(d), value: 110.0 }).collect() };
        let mut far_points: Vec<Observation> = (0..24).map(|d| Observation { time: day(d), value: 50.0 }).collect();
        far_points.push(Observation { time: day(99), value: 1.0 });   // no market value that day
        let far = ModelSeries { name: "far".into(), points: far_points };
        let fits = rank_models(market, vec![far, close]);
        assert_eq!(fits.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["close", "far"]);
        assert!((fits[0].typical - 1.1).abs() < 1e-12 && fits[0].bias > 0.0 && fits[0].months == 24);
        assert!((fits[1].typical - 2.0).abs() < 1e-12 && fits[1].bias < 0.0);
    }

    fn company(ticker: &str, industry: &str, market_value: f64, book: f64, earnings: f64) -> ValuationInputs {
        ValuationInputs {
            ticker: ticker.into(), industry: industry.into(), market_value, book, earnings: Some(earnings),
            earnings_3y: None, operating_cash_flow: None, leverage: None, rnd_to_book: None, roe: None,
            cost_of_equity: None, persistence: None,
        }
    }

    #[test]
    fn lists_the_models() {
        let names: Vec<String> = valuation_models().into_iter().map(|m| m.name).collect();
        assert!(names.contains(&"fitted".to_string()) && names.contains(&"book".to_string()));
    }

    /// The same values as the crate's own cross-validation, which the
    /// server stores: the export changes nothing.
    #[test]
    fn values_as_the_server_does() {
        let panel: Vec<ValuationInputs> = (0..40).map(|i| {
            let book = 10.0 + i as f64;
            company(&format!("T{}", i), if i % 2 == 0 { "28" } else { "36" }, book * (1.5 + (i % 5) as f64 * 0.2), book, book * 0.12)
        }).collect();
        let companies: Vec<valuation::Company> = panel.iter().cloned().map(Into::into).collect();
        for m in valuation::models::all() {
            let expected = valuation::cross_validate(&[valuation::models::all().into_iter().find(|x| x.name() == m.name()).unwrap()], &companies, valuation::FOLDS).pop().unwrap();
            assert_eq!(model_values(m.name().to_string(), panel.clone()), expected, "{}", m.name());
        }
        assert_eq!(model_values("no such model".into(), panel.clone()), vec![None; 40]);
        // Book value is book value.
        assert_eq!(model_values("book".into(), panel.clone())[3], Some(13.0));
    }
}

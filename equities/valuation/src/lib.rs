//! Valuation models: each explains a company's market value at a date from
//! what is known at that date (MODELS.md, "the level"), and the evaluation
//! that measures how close each comes to the market.
//!
//! A model sees one date's cross-section of companies: `fit` on some of them
//! (the multiples take medians, the regressions fit coefficients; the
//! present value models need nothing), then `value` the others. Scoring is
//! always out of sample: `cross_validate` values each company with a model
//! fitted on the others, never on itself.
//!
//! The inputs are numbers, in each company's own currency; ratios (leverage,
//! R&D to book) come from the company's own statements, so they don't depend
//! on the currency its shares trade in.

pub mod evaluate;
pub mod inputs;
pub mod models;

pub use evaluate::{score, Score};
pub use models::all;

/// A company at a date: what a model may use, and its market value (the
/// answer, which a model sees only for the companies it is fitted on).
#[derive(Clone, Debug, Default)]
pub struct Company {
    pub ticker: String,
    /// The first two digits of its SIC code: the industry its peers share.
    pub industry: String,
    /// Shares outstanding times the close, in its listing's currency.
    pub market_value: f64,
    /// Shareholders' equity, as of the latest report filed by the date.
    pub book: f64,
    /// Net income over the last four quarters.
    pub earnings: Option<f64>,
    /// Net income averaged over the last three fiscal years, so that one
    /// year's write-down or windfall moves it by a third.
    pub earnings_3y: Option<f64>,
    /// Cash from operations over the last fiscal year: earnings with the
    /// non-cash charges (write-downs, impairments, depreciation) added back.
    pub operating_cash_flow: Option<f64>,
    /// Debt over debt plus equity, from its statements.
    pub leverage: Option<f64>,
    /// Research and development over the last year, over book value.
    pub rnd_to_book: Option<f64>,
    /// Return on equity over the last four quarters.
    pub roe: Option<f64>,
    /// Ohlson's inputs (equities::valuation): the cost of equity, and the
    /// persistence of its excess return estimated from its annual reports.
    pub cost_of_equity: Option<f64>,
    pub persistence: Option<f64>,
}

impl Company {
    pub fn price_to_book(&self) -> f64 {
        self.market_value / self.book
    }
}

/// A valuation model: fitted on some companies at a date, it values others.
pub trait Model: Sync {
    /// A short name, the key of its values in the store: "industry_pb".
    fn name(&self) -> &'static str;
    /// What it is, in a line, for a menu.
    fn description(&self) -> &'static str;
    /// Fitted on `train` (market values known), ready to value others: as
    /// data (models::Fitted), so it can be published and read elsewhere.
    fn fit(&self, train: &[&Company]) -> models::Fitted;
}

/// The folds the companies are split into for [`cross_validate`]: the server
/// (load-valuation) and the apps use the same, so their values agree.
pub const FOLDS: usize = 5;

/// Each company valued by each model fitted on the other companies: the
/// companies split into `folds` by ticker, each fold valued by models
/// fitted on the rest. `[model][company]`.
pub fn cross_validate(models: &[Box<dyn Model>], companies: &[Company], folds: usize) -> Vec<Vec<Option<f64>>> {
    let fold_of: Vec<usize> = companies.iter().map(|c| fold(&c.ticker, folds)).collect();
    models.iter().map(|model| {
        let mut values = vec![None; companies.len()];
        for f in 0..folds {
            let train: Vec<&Company> = companies.iter().zip(&fold_of).filter(|(_, g)| **g != f).map(|(c, _)| c).collect();
            let fitted = model.fit(&train);
            for (i, c) in companies.iter().enumerate() {
                if fold_of[i] == f {
                    values[i] = fitted.value(c).filter(|v| v.is_finite() && *v > 0.0);
                }
            }
        }
        values
    }).collect()
}

/// A ticker's fold: stable across dates and runs (FNV-1a of its bytes), so
/// a company is always valued by models that never saw it that date.
pub fn fold(ticker: &str, folds: usize) -> usize {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in ticker.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    (h % folds as u64) as usize
}

/// Every model fitted on a date's whole cross-section, as the batch job
/// publishes it (load-valuation) for the apps to value the companies they
/// keep with, out of sample (no company they value need have been in it).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Published {
    /// The date fitted, "2026-11-27".
    pub date: String,
    pub models: Vec<PublishedModel>,
}

/// One model as published: its name and description, as the menus show
/// them, and its fit.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PublishedModel {
    pub name: String,
    pub description: String,
    pub fitted: models::Fitted,
}

/// Each of `models` fitted on all of `companies`, at `date`.
pub fn publish(models: &[Box<dyn Model>], companies: &[Company], date: &str) -> Published {
    let train: Vec<&Company> = companies.iter().collect();
    Published {
        date: date.to_string(),
        models: models.iter().map(|m| PublishedModel {
            name: m.name().to_string(), description: m.description().to_string(), fitted: m.fit(&train),
        }).collect(),
    }
}

/// The median of `v`, None when empty.
pub fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

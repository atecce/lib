//! The models of MODELS.md's table: baselines, multiples, Ohlson's present
//! value, and regressions fitted to prices.

use std::collections::HashMap;

use crate::{median, Company, Fitted, Model};

/// Every model, in the order a menu lists them.
pub fn all() -> Vec<Box<dyn Model>> {
    vec![
        Box::new(Fitted2005 { rnd: false, earnings: Earnings::Latest }),
        Box::new(Fitted2005 { rnd: false, earnings: Earnings::Both }),
        Box::new(Fitted2005 { rnd: false, earnings: Earnings::CashFlow }),
        Box::new(Fitted2005 { rnd: false, earnings: Earnings::ThreeYears }),
        Box::new(Fitted2005 { rnd: true, earnings: Earnings::Latest }),
        Box::new(IndustryMultiple { earnings: false }),
        Box::new(IndustryMultiple { earnings: true }),
        Box::new(MarketMultiple),
        Box::new(Ohlson),
        Box::new(Book),
    ]
}

/// A fitted model that is a closure over what it learned.
struct Closure<F: Fn(&Company) -> Option<f64>>(F);

impl<F: Fn(&Company) -> Option<f64>> Fitted for Closure<F> {
    fn value(&self, c: &Company) -> Option<f64> {
        (self.0)(c)
    }
}

/// Book value: a price-to-book of 1, what Ohlson's model gives when excess
/// returns don't last at all. The floor of the baselines.
pub struct Book;

impl Model for Book {
    fn name(&self) -> &'static str { "book" }
    fn description(&self) -> &'static str { "Book value (price-to-book of 1)" }
    fn fit(&self, _: &[&Company]) -> Box<dyn Fitted> {
        Box::new(Closure(|c: &Company| Some(c.book)))
    }
}

/// Book value at the market's median price-to-book.
pub struct MarketMultiple;

impl Model for MarketMultiple {
    fn name(&self) -> &'static str { "market_pb" }
    fn description(&self) -> &'static str { "Book value at the market's median price-to-book" }
    fn fit(&self, train: &[&Company]) -> Box<dyn Fitted> {
        let m = median(train.iter().map(|c| c.price_to_book()).collect());
        Box::new(Closure(move |c: &Company| Some(c.book * m?)))
    }
}

/// The industry's median multiple: price-to-book times book value, or
/// price-to-earnings times earnings where earnings are positive. Industries
/// with fewer than three companies in training value nothing.
pub struct IndustryMultiple {
    pub earnings: bool,
}

impl Model for IndustryMultiple {
    fn name(&self) -> &'static str { if self.earnings { "industry_pe" } else { "industry_pb" } }
    fn description(&self) -> &'static str {
        if self.earnings { "Earnings at the industry's median price-to-earnings" } else { "Book value at the industry's median price-to-book" }
    }
    fn fit(&self, train: &[&Company]) -> Box<dyn Fitted> {
        let earnings = self.earnings;
        let mut by: HashMap<String, Vec<f64>> = HashMap::new();
        for c in train {
            let multiple = if earnings {
                match c.earnings { Some(e) if e > 0.0 => c.market_value / e, _ => continue }
            } else {
                c.price_to_book()
            };
            by.entry(c.industry.clone()).or_default().push(multiple);
        }
        let medians: HashMap<String, f64> = by.into_iter()
            .filter(|(_, v)| v.len() >= 3)
            .filter_map(|(k, v)| Some((k, median(v)?)))
            .collect();
        Box::new(Closure(move |c: &Company| {
            let m = medians.get(&c.industry)?;
            if earnings { c.earnings.filter(|e| *e > 0.0).map(|e| e * m) } else { Some(c.book * m) }
        }))
    }
}

/// Ohlson's (1995) residual income model with ν = 0, as this project
/// estimates it (VALUATION.md 2): price-to-book 1 + ω/(R − ω)·(ROE − r),
/// R = 1 + r, with the company's own cost of equity and persistence.
pub struct Ohlson;

/// Ohlson's price-to-book: None where ω ≥ R (no finite value).
pub fn ohlson_price_to_book(roe: f64, r: f64, omega: f64) -> Option<f64> {
    let big_r = 1.0 + r;
    (omega < big_r).then(|| 1.0 + omega / (big_r - omega) * (roe - r))
}

impl Model for Ohlson {
    fn name(&self) -> &'static str { "ohlson" }
    fn description(&self) -> &'static str { "Ohlson (residual income, estimated r and ω)" }
    fn fit(&self, _: &[&Company]) -> Box<dyn Fitted> {
        Box::new(Closure(|c: &Company| {
            let pb = ohlson_price_to_book(c.roe?, c.cost_of_equity?, c.persistence?)?;
            Some(c.book * pb)
        }))
    }
}

/// Rhodes-Kropf, Robinson and Viswanathan (2005): log market value on log
/// book value, log |earnings| (with a loss indicator, and its interaction:
/// the market values losses differently), and leverage, with an intercept
/// for each industry, refitted at each date. With `rnd`, also log(1 + R&D
/// over book): the intangible capital book value leaves out. `earnings` is
/// which measure of them (MODELS.md: a one-time loss otherwise looks
/// lasting). Missing leverage or R&D enters as zero with an indicator.
pub struct Fitted2005 {
    pub rnd: bool,
    pub earnings: Earnings,
}

/// The earnings a fitted model uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Earnings {
    /// Net income over the last four quarters.
    Latest,
    /// Net income averaged over the last three fiscal years.
    ThreeYears,
    /// Cash from operations over the last fiscal year: write-downs added back.
    CashFlow,
    /// Both the last four quarters' net income and the last year's cash
    /// from operations, for the fit to weigh.
    Both,
}

impl Fitted2005 {
    /// The fundamentals' columns for a company, after the industry ones;
    /// None without book value or earnings.
    fn features(&self, c: &Company) -> Option<Vec<f64>> {
        let e = match self.earnings {
            Earnings::Latest => c.earnings,
            Earnings::ThreeYears => c.earnings_3y,
            Earnings::CashFlow => c.operating_cash_flow,
            Earnings::Both => c.earnings,
        }.filter(|e| *e != 0.0)?;
        if c.book <= 0.0 {
            return None;
        }
        let loss = if e < 0.0 { 1.0 } else { 0.0 };
        let log_e = e.abs().ln();
        let mut f = vec![c.book.ln(), log_e, loss, loss * log_e,
                         c.leverage.unwrap_or(0.0), if c.leverage.is_none() { 1.0 } else { 0.0 }];
        if self.earnings == Earnings::Both {
            // Positive cash flow's log, or zero with an indicator.
            let cfo = c.operating_cash_flow.filter(|x| *x > 0.0);
            f.push(cfo.map(f64::ln).unwrap_or(0.0));
            f.push(if cfo.is_none() { 1.0 } else { 0.0 });
        }
        if self.rnd {
            f.push(c.rnd_to_book.map(|r| r.max(0.0).ln_1p()).unwrap_or(0.0));
            f.push(if c.rnd_to_book.is_none() { 1.0 } else { 0.0 });
        }
        Some(f)
    }
}

impl Model for Fitted2005 {
    fn name(&self) -> &'static str {
        match (self.rnd, self.earnings) {
            (true, _) => "fitted_rnd",
            (false, Earnings::ThreeYears) => "fitted_3y",
            (false, Earnings::CashFlow) => "fitted_cash",
            (false, Earnings::Both) => "fitted_both",
            (false, Earnings::Latest) => "fitted",
        }
    }
    fn description(&self) -> &'static str {
        match (self.rnd, self.earnings) {
            (true, _) => "Fitted to prices, with R&D (book, earnings, leverage, R&D, industry)",
            (false, Earnings::ThreeYears) => "Fitted to prices, three years' earnings (book, earnings averaged, leverage, industry)",
            (false, Earnings::CashFlow) => "Fitted to prices, operating cash flow (book, cash from operations, leverage, industry)",
            (false, Earnings::Both) => "Fitted to prices, earnings and cash flow (book, both, leverage, industry)",
            (false, Earnings::Latest) => "Fitted to prices (book, earnings, leverage, industry)",
        }
    }
    fn fit(&self, train: &[&Company]) -> Box<dyn Fitted> {
        // An intercept for each industry with three or more companies; the
        // rest share one.
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for c in train {
            *counts.entry(c.industry.as_str()).or_default() += 1;
        }
        let mut industries: Vec<String> = counts.into_iter().filter(|(_, n)| *n >= 3).map(|(k, _)| k.to_string()).collect();
        industries.sort();
        let index: HashMap<String, usize> = industries.iter().enumerate().map(|(i, k)| (k.clone(), i)).collect();
        let groups = industries.len() + 1;
        let row = |c: &Company| -> Option<Vec<f64>> {
            let mut r = vec![0.0; groups];
            r[*index.get(&c.industry).unwrap_or(&industries.len())] = 1.0;
            r.extend(self.features(c)?);
            Some(r)
        };
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for c in train {
            if let Some(r) = row(c) {
                x.push(r);
                y.push(c.market_value.ln());
            }
        }
        let beta = if x.len() > groups + 8 { stats::regression::least_squares(&x, &y, 1e-6).map(|f| f.coefficients) } else { None };
        let me = Fitted2005 { rnd: self.rnd, earnings: self.earnings };
        Box::new(Closure(move |c: &Company| {
            let beta = beta.as_ref()?;
            let mut r = vec![0.0; groups];
            r[*index.get(&c.industry).unwrap_or(&industries.len())] = 1.0;
            r.extend(me.features(c)?);
            Some(r.iter().zip(beta).map(|(a, b)| a * b).sum::<f64>().exp())
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn company(ticker: &str, industry: &str, book: f64, earnings: f64, market_value: f64) -> Company {
        Company { ticker: ticker.into(), industry: industry.into(), book, earnings: Some(earnings), market_value, ..Default::default() }
    }

    #[test]
    fn industry_multiples_take_the_peers_median() {
        let train = [company("A", "36", 10.0, 1.0, 20.0), company("B", "36", 10.0, 2.0, 40.0), company("C", "36", 10.0, 1.0, 30.0)];
        let refs: Vec<&Company> = train.iter().collect();
        let me = company("D", "36", 5.0, 0.5, 0.0);
        // Price-to-book 2, 4, 3: median 3. Price-to-earnings 20, 20, 30: median 20.
        assert_eq!(IndustryMultiple { earnings: false }.fit(&refs).value(&me), Some(15.0));
        assert_eq!(IndustryMultiple { earnings: true }.fit(&refs).value(&me), Some(10.0));
        assert_eq!(IndustryMultiple { earnings: false }.fit(&refs).value(&company("E", "60", 5.0, 0.5, 0.0)), None);
    }

    #[test]
    fn ohlson_is_book_when_nothing_persists() {
        assert_eq!(ohlson_price_to_book(0.2, 0.08, 0.0), Some(1.0));
        // ω = 0.5, R = 1.08: 1 + 0.5/0.58 × 0.12.
        assert!((ohlson_price_to_book(0.2, 0.08, 0.5).unwrap() - (1.0 + 0.5 / 0.58 * 0.12)).abs() < 1e-12);
        assert_eq!(ohlson_price_to_book(0.2, 0.08, 1.1), None);
    }

    #[test]
    fn the_regression_recovers_a_market_that_prices_by_it() {
        // Market value = 2 × book^0.5 × earnings^0.5 in one industry: the
        // fit should value a new company by the same rule.
        let mut train = Vec::new();
        for i in 1..40 {
            let (b, e) = (10.0 * i as f64, 1.0 + (i % 7) as f64);
            train.push(company(&format!("T{i}"), "36", b, e, 2.0 * b.sqrt() * e.sqrt()));
        }
        let refs: Vec<&Company> = train.iter().collect();
        let fitted = Fitted2005 { rnd: false, earnings: Earnings::Latest }.fit(&refs);
        let v = fitted.value(&company("X", "36", 250.0, 4.0, 0.0)).unwrap();
        assert!((v / (2.0 * 250f64.sqrt() * 2.0) - 1.0).abs() < 1e-3, "{}", v);
    }
}

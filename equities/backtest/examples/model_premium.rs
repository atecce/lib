//! Does the valuation model's premium mean anything? The market's price-to-
//! book over the model's (market.model_premium, VALUATION.md 2: Ohlson with
//! r and ω estimated from what was known each day), tested two ways:
//!
//! 1. Across companies: each month end, the companies in fifths by premium,
//!    and each fifth's total return over the next twelve months (adjusted
//!    closes: dividends reinvested) over that month's average; and the rank
//!    correlation of premium and return. Frankel and Lee (1998) found value
//!    over price predicts returns this way.
//! 2. Over time, within each company: whether its premium reverts to its own
//!    level (the half-life of its deviation), and whether a premium high
//!    against its own previous three years predicts a lower return.
//!
//! Twelve-month returns overlap month to month, so the t-statistics use one
//! cross-section a year (December's): independent observations.
//!
//!     cargo run --release -p backtest --example model_premium

use std::collections::{BTreeMap, HashMap};
use std::error::Error;

use chrono::{Datelike, NaiveDate};

/// (ticker, month end, premium) and the prices to measure returns from.
struct Data {
    premiums: Vec<(String, NaiveDate, f64)>,
    prices: HashMap<String, Vec<(NaiveDate, f64)>>,
}

fn load() -> Result<Data, Box<dyn Error>> {
    let mut db = postgres::Client::connect(&store::default_url(), postgres::NoTls)?;
    let premiums = db.query(
        "SELECT DISTINCT ON (ticker, date_trunc('month', date)) ticker, date, model_premium
         FROM market WHERE model_premium IS NOT NULL
         ORDER BY ticker, date_trunc('month', date), date DESC", &[])?
        .iter().map(|r| (r.get::<_, String>(0), r.get(1), r.get(2))).collect::<Vec<(String, NaiveDate, f64)>>();
    let tickers: Vec<String> = { let mut t: Vec<String> = premiums.iter().map(|p| p.0.clone()).collect(); t.sort(); t.dedup(); t };
    let mut prices: HashMap<String, Vec<(NaiveDate, f64)>> = HashMap::new();
    for r in db.query("SELECT ticker, date, adj_close FROM price WHERE ticker = ANY($1) AND adj_close > 0 ORDER BY ticker, date", &[&tickers])? {
        prices.entry(r.get(0)).or_default().push((r.get(1), r.get(2)));
    }
    Ok(Data { premiums, prices })
}

/// The adjusted close on the first trading day on or after `day`, within a
/// week.
fn close_on_or_after(prices: &[(NaiveDate, f64)], day: NaiveDate) -> Option<f64> {
    let i = prices.partition_point(|(d, _)| *d < day);
    prices.get(i).filter(|(d, _)| (*d - day).num_days() <= 7).map(|(_, p)| *p)
}

/// Total return over the twelve months after `day`.
fn forward_return(prices: &[(NaiveDate, f64)], day: NaiveDate) -> Option<f64> {
    let start = close_on_or_after(prices, day)?;
    let end = close_on_or_after(prices, day.checked_add_months(chrono::Months::new(12))?)?;
    Some(end / start - 1.0)
}

fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len() as f64 }

fn t_stat(v: &[f64]) -> f64 {
    let m = mean(v);
    let var = v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 - 1.0);
    m / (var / v.len() as f64).sqrt()
}

/// Spearman's rank correlation.
fn spearman(a: &[f64], b: &[f64]) -> f64 {
    let rank = |v: &[f64]| {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&i, &j| v[i].total_cmp(&v[j]));
        let mut r = vec![0.0; v.len()];
        for (k, &i) in idx.iter().enumerate() { r[i] = k as f64 }
        r
    };
    let (ra, rb) = (rank(a), rank(b));
    let (ma, mb) = (mean(&ra), mean(&rb));
    let cov: f64 = ra.iter().zip(&rb).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let va: f64 = ra.iter().map(|x| (x - ma).powi(2)).sum();
    let vb: f64 = rb.iter().map(|y| (y - mb).powi(2)).sum();
    cov / (va * vb).sqrt()
}

/// Each month: (signal, forward return over the month's mean) for the
/// companies with both, in fifths by signal (low to high): the mean excess
/// per fifth over the months, the mean rank correlation, and t-statistics
/// from December's cross-sections only.
fn sort_test(title: &str, by_month: &BTreeMap<NaiveDate, Vec<(f64, f64)>>) {
    let mut fifths: [Vec<f64>; 5] = Default::default();
    let mut spread_dec = Vec::new();
    let (mut rho, mut rho_dec, mut months, mut companies) = (Vec::new(), Vec::new(), 0, 0);
    for (month, rows) in by_month {
        if rows.len() < 25 { continue }
        let avg = mean(&rows.iter().map(|r| r.1).collect::<Vec<_>>());
        let mut sorted = rows.clone();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = sorted.len();
        let mut means = [0.0; 5];
        for (k, f) in fifths.iter_mut().enumerate() {
            let part: Vec<f64> = sorted[k * n / 5..(k + 1) * n / 5].iter().map(|r| r.1 - avg).collect();
            means[k] = mean(&part);
            f.push(means[k]);
        }
        let r = spearman(&sorted.iter().map(|r| r.0).collect::<Vec<_>>(), &sorted.iter().map(|r| r.1).collect::<Vec<_>>());
        rho.push(r);
        if month.month() == 12 { spread_dec.push(means[4] - means[0]); rho_dec.push(r) }
        months += 1;
        companies += n;
    }
    println!("\n{}", title);
    if months == 0 { println!("  too few companies a month (25 needed)"); return }
    println!("  {} months, {:.0} companies a month on average", months, companies as f64 / months as f64);
    for (k, f) in fifths.iter().enumerate() {
        let label = ["lowest", "2", "3", "4", "highest"][k];
        println!("  {:<8} next 12 months over the month's average: {:+6.1}%", label, 100.0 * mean(f));
    }
    println!("  highest less lowest: {:+.1}% a year; December cross-sections: {:+.1}%, t = {:.2} ({} years)",
        100.0 * (mean(&fifths[4]) - mean(&fifths[0])), 100.0 * mean(&spread_dec),
        if spread_dec.len() > 2 { t_stat(&spread_dec) } else { f64::NAN }, spread_dec.len());
    println!("  rank correlation, signal and return: {:+.3} (December: {:+.3}, t = {:.2})",
        mean(&rho), if rho_dec.is_empty() { f64::NAN } else { mean(&rho_dec) },
        if rho_dec.len() > 2 { t_stat(&rho_dec) } else { f64::NAN });
}

fn main() -> Result<(), Box<dyn Error>> {
    let data = load()?;
    // log(1 + premium): the premium as a log ratio of prices, so a company at
    // 20 times the model doesn't dominate.
    let mut by_ticker: HashMap<&str, Vec<(NaiveDate, f64)>> = HashMap::new();
    for (t, d, p) in &data.premiums {
        if *p > -1.0 { by_ticker.entry(t.as_str()).or_default().push((*d, (1.0 + p).ln())) }
    }
    println!("{} companies with the model, {} company-months", by_ticker.len(), data.premiums.len());

    // 1. Across companies: the premium itself.
    let mut across: BTreeMap<NaiveDate, Vec<(f64, f64)>> = BTreeMap::new();
    // 2b. Within each company: the premium against its previous 36 months.
    let mut within: BTreeMap<NaiveDate, Vec<(f64, f64)>> = BTreeMap::new();
    // 2a. Reversion: (deviation from the company's mean, next month's).
    let mut pairs = Vec::new();
    for (t, series) in &by_ticker {
        let Some(prices) = data.prices.get(*t) else { continue };
        let level = mean(&series.iter().map(|s| s.1).collect::<Vec<_>>());
        for w in series.windows(2) {
            if (w[1].0 - w[0].0).num_days() <= 35 { pairs.push((w[0].1 - level, w[1].1 - level)) }
        }
        for (i, &(day, lp)) in series.iter().enumerate() {
            let month = NaiveDate::from_ymd_opt(day.year(), day.month(), 1).unwrap();
            let Some(fwd) = forward_return(prices, day) else { continue };
            across.entry(month).or_default().push((lp, fwd));
            if i >= 36 {
                let past: Vec<f64> = series[i - 36..i].iter().map(|s| s.1).collect();
                let (m, sd) = (mean(&past), (past.iter().map(|x| (x - mean(&past)).powi(2)).sum::<f64>() / 35.0).sqrt());
                if sd > 0.0 { within.entry(month).or_default().push(((lp - m) / sd, fwd)) }
            }
        }
    }

    sort_test("1. Across companies, by the market's premium over the model:", &across);

    // AR(1) of deviations from each company's own mean (the mean is the
    // whole sample's: a description of reversion, not a forecast).
    let num: f64 = pairs.iter().map(|(a, b)| a * b).sum();
    let den: f64 = pairs.iter().map(|(a, _)| a * a).sum();
    let phi = num / den;
    println!("\n2a. Within each company, month to month: deviation from its own level kept {:.3} a month;", phi);
    if phi > 0.0 && phi < 1.0 {
        println!("    half-life {:.0} months ({} month pairs)", (0.5f64).ln() / phi.ln(), pairs.len());
    }

    sort_test("2b. Within each company, by its premium against its previous 36 months (z-score):", &within);

    // 3. Against the factors: the same sorts, held a month.
    let factors = french::factors()?;
    let mut monthly_across: BTreeMap<NaiveDate, Vec<(f64, f64)>> = BTreeMap::new();
    let mut monthly_within: BTreeMap<NaiveDate, Vec<(f64, f64)>> = BTreeMap::new();
    for (t, series) in &by_ticker {
        let Some(prices) = data.prices.get(*t) else { continue };
        for (i, &(day, lp)) in series.iter().enumerate() {
            let month = NaiveDate::from_ymd_opt(day.year(), day.month(), 1).unwrap();
            let (Some(a), Some(b)) = (close_on_or_after(prices, day), close_on_or_after(prices, day.checked_add_months(chrono::Months::new(1)).unwrap())) else { continue };
            let ret = b / a - 1.0;
            monthly_across.entry(month).or_default().push((lp, ret));
            if i >= 36 {
                let past: Vec<f64> = series[i - 36..i].iter().map(|s| s.1).collect();
                let m = mean(&past);
                let sd = (past.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 35.0).sqrt();
                if sd > 0.0 { monthly_within.entry(month).or_default().push(((lp - m) / sd, ret)) }
            }
        }
    }
    factor_test("3a. Across companies, by the premium, against the Fama-French factors and momentum:", &monthly_across, &factors);
    factor_test("3b. Within each company, by its premium against its own past 36 months:", &monthly_within, &factors);
    Ok(())
}

/// Least squares of `y` on `x` (each row: the regressors, a constant
/// first): the coefficients and their t-statistics.
fn ols(x: &[Vec<f64>], y: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    let (n, k) = (y.len(), x.first()?.len());
    if n <= k { return None }
    // X'X, augmented with the identity, inverted by Gauss-Jordan.
    let mut a = vec![vec![0.0; 2 * k]; k];
    for i in 0..k {
        for j in 0..k { a[i][j] = x.iter().map(|r| r[i] * r[j]).sum() }
        a[i][k + i] = 1.0;
    }
    for c in 0..k {
        let p = (c..k).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-14 { return None }
        a.swap(c, p);
        let d = a[c][c];
        for v in a[c].iter_mut() { *v /= d }
        for r in 0..k {
            if r != c {
                let f = a[r][c];
                let row_c = a[c].clone();
                for (v, w) in a[r].iter_mut().zip(row_c) { *v -= f * w }
            }
        }
    }
    let inv: Vec<Vec<f64>> = a.iter().map(|r| r[k..].to_vec()).collect();
    let xty: Vec<f64> = (0..k).map(|i| x.iter().zip(y).map(|(r, yv)| r[i] * yv).sum()).collect();
    let beta: Vec<f64> = (0..k).map(|i| (0..k).map(|j| inv[i][j] * xty[j]).sum()).collect();
    let resid: f64 = x.iter().zip(y).map(|(r, yv)| { let fit: f64 = r.iter().zip(&beta).map(|(a, b)| a * b).sum(); (yv - fit).powi(2) }).sum();
    let s2 = resid / (n - k) as f64;
    let t = (0..k).map(|i| beta[i] / (s2 * inv[i][i]).sqrt()).collect();
    Some((beta, t))
}

/// Each month: the highest fifth by `signal` less the lowest, held one
/// month, equal weights; regressed on the market, the five Fama-French
/// factors and momentum for the month held. The alpha is what the signal
/// predicts beyond them.
pub fn factor_test(title: &str, by_month: &BTreeMap<NaiveDate, Vec<(f64, f64)>>, factors: &BTreeMap<NaiveDate, french::Factors>) {
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for (month, rows) in by_month {
        if rows.len() < 25 { continue }
        let held = month.checked_add_months(chrono::Months::new(1)).unwrap();
        let Some(f) = factors.get(&held) else { continue };
        let mut sorted = rows.clone();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = sorted.len();
        let high = mean(&sorted[4 * n / 5..].iter().map(|r| r.1).collect::<Vec<_>>());
        let low = mean(&sorted[..n / 5].iter().map(|r| r.1).collect::<Vec<_>>());
        y.push(high - low);
        x.push(vec![1.0, f.mkt_rf, f.smb, f.hml, f.rmw, f.cma, f.mom]);
    }
    println!("\n{}", title);
    match ols(&x, &y) {
        None => println!("  too few months ({})", y.len()),
        Some((b, t)) => {
            println!("  {} months; highest less lowest fifth, held a month: {:+.2}% a month on average", y.len(), 100.0 * mean(&y));
            println!("  alpha {:+.2}% a month (t = {:.2}), {:+.1}% a year", 100.0 * b[0], t[0], 100.0 * b[0] * 12.0);
            for (i, name) in ["Mkt-RF", "SMB", "HML (value)", "RMW (profitability)", "CMA (investment)", "Mom"].iter().enumerate() {
                println!("  {:<20} {:+.2} (t = {:.2})", name, b[i + 1], t[i + 1]);
            }
        }
    }
}

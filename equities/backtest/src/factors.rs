//! The Fama-French test of a signal: each month, the companies with the
//! highest fifth of the signal less the lowest, held a month, regressed on
//! the market, the five Fama-French factors and momentum (the `french`
//! crate reads them). The alpha is what the signal predicts beyond them.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::mean;

/// Least squares of `y` on `x` (each row: the regressors, a constant
/// first): the coefficients and their t-statistics.
pub fn ols(x: &[Vec<f64>], y: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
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

/// One month's factor returns, as fractions (French publishes percent; the
/// `french` crate reads them into this).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Factors {
    /// The market over the risk-free rate.
    pub mkt_rf: f64,
    /// Small minus big.
    pub smb: f64,
    /// High minus low book-to-market: value.
    pub hml: f64,
    /// Robust minus weak operating profitability.
    pub rmw: f64,
    /// Conservative minus aggressive investment.
    pub cma: f64,
    /// The one-month Treasury bill.
    pub rf: f64,
    /// Winners minus losers over the year before (skipping the last month).
    pub mom: f64,
}

/// What [`factor_test`] found: the long-short spread's months and mean,
/// and its regression on the factors (alpha first), with t-statistics.
/// Displays as a short report.
#[derive(Clone, Debug)]
pub struct FactorTest {
    pub months: usize,
    pub mean: f64,
    /// Alpha, then Mkt-RF, SMB, HML, RMW, CMA, Mom; `None` with too few months.
    pub fit: Option<(Vec<f64>, Vec<f64>)>,
}

/// The regressors' names, in [`FactorTest::fit`]'s order after alpha.
pub const FACTOR_NAMES: [&str; 6] = ["Mkt-RF", "SMB", "HML (value)", "RMW (profitability)", "CMA (investment)", "Mom"];

/// Each month: the highest fifth by `signal` less the lowest, held one
/// month, equal weights; regressed on the market, the five Fama-French
/// factors and momentum for the month held. The alpha is what the signal
/// predicts beyond them.
pub fn factor_test(by_month: &BTreeMap<NaiveDate, Vec<(f64, f64)>>, factors: &BTreeMap<NaiveDate, Factors>) -> FactorTest {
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
    FactorTest { months: y.len(), mean: mean(&y), fit: ols(&x, &y) }
}

impl std::fmt::Display for FactorTest {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.fit {
            None => writeln!(out, "  too few months ({})", self.months),
            Some((b, t)) => {
                writeln!(out, "  {} months; highest less lowest fifth, held a month: {:+.2}% a month on average", self.months, 100.0 * self.mean)?;
                writeln!(out, "  alpha {:+.2}% a month (t = {:.2}), {:+.1}% a year", 100.0 * b[0], t[0], 100.0 * b[0] * 12.0)?;
                for (i, name) in FACTOR_NAMES.iter().enumerate() {
                    writeln!(out, "  {:<20} {:+.2} (t = {:.2})", name, b[i + 1], t[i + 1])?;
                }
                Ok(())
            }
        }
    }
}

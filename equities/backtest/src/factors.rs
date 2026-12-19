//! The Fama-French test of a signal: each month, the companies with the
//! highest fifth of the signal less the lowest, held a month, regressed on
//! the market, the five Fama-French factors and momentum
//! (equities::sources::french reads them). The alpha is what the signal
//! predicts beyond them.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use equities::characteristics::{Characteristic, Characteristics};
use equities::sources::french::Factors;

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

/// One company in a month's sort: its characteristics that month (its
/// size for the split and the weights, the one sorted on) and its return
/// over the month after.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub characteristics: Characteristics,
    pub next_return: f64,
}

/// A month's 2×3 sort, as Fama and French build their factors: companies
/// split at the median size into small and big, and at the 30th and 70th
/// percentiles of the characteristic into low, middle and high; each of the
/// six portfolios' return value-weighted. `spread` is high minus low (each
/// averaged over small and big; HML, RMW), or low minus high for
/// investment (CMA, conservative minus aggressive); `small_minus_big`
/// is the three small portfolios' average less the three big ones'.
/// (Characteristic::low_minus_high says which way.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoByThree {
    pub spread: f64,
    pub small_minus_big: f64,
}

/// `members`' 2×3 sort on characteristic `on` (breakpoints from these
/// companies themselves, where French's are NYSE's), among those with a
/// size and `on`; None when any of the six portfolios is empty.
pub fn two_by_three(members: &[Member], on: Characteristic) -> Option<TwoByThree> {
    // Each member's (size, characteristic, return), where it has them.
    let members: Vec<(f64, f64, f64)> = members.iter().filter_map(|m| {
        Some((m.characteristics.size?, m.characteristics.get(on)?, m.next_return))
    }).collect();
    let quantile = |mut v: Vec<f64>, q: f64| -> Option<f64> {
        if v.is_empty() { return None }
        v.sort_by(f64::total_cmp);
        Some(v[((v.len() - 1) as f64 * q).round() as usize])
    };
    let size_cut = quantile(members.iter().map(|m| m.0).collect(), 0.5)?;
    let c: Vec<f64> = members.iter().map(|m| m.1).collect();
    let (lo_cut, hi_cut) = (quantile(c.clone(), 0.3)?, quantile(c, 0.7)?);
    // [small/big][low/middle/high]: (Σ weight × return, Σ weight).
    let mut p = [[(0.0, 0.0); 3]; 2];
    for &(size, characteristic, next_return) in members.iter().filter(|m| m.0 > 0.0 && m.2.is_finite() && m.1.is_finite()) {
        let s = usize::from(size >= size_cut);
        let k = if characteristic <= lo_cut { 0 } else if characteristic >= hi_cut { 2 } else { 1 };
        p[s][k].0 += size * next_return;
        p[s][k].1 += size;
    }
    let r = |s: usize, k: usize| -> Option<f64> { (p[s][k].1 > 0.0).then(|| p[s][k].0 / p[s][k].1) };
    let (sl, sm, sh, bl, bm, bh) = (r(0, 0)?, r(0, 1)?, r(0, 2)?, r(1, 0)?, r(1, 1)?, r(1, 2)?);
    let high_minus_low = (sh + bh) / 2.0 - (sl + bl) / 2.0;
    Some(TwoByThree {
        spread: if on.low_minus_high() { -high_minus_low } else { high_minus_low },
        small_minus_big: (sl + sm + sh) / 3.0 - (bl + bm + bh) / 3.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// High characteristics earn 2% more, small companies 1% more: the
    /// spread and small-minus-big recover them; flipped for CMA.
    #[test]
    fn sorts_two_by_three() {
        // Characteristics 0..29, each held by a small and a big company: the
        // 30th percentile cut is 9, the 70th 20.
        let members: Vec<Member> = (0..60).map(|i| {
            let (small, c) = (i % 2 == 0, (i / 2) as f64);
            let size = if small { 1.0 } else { 10.0 } + i as f64 * 0.001;
            Member {
                characteristics: Characteristics { size: Some(size), book_to_market: Some(c), investment: Some(c), ..Default::default() },
                next_return: 0.01 + if c >= 20.0 { 0.02 } else { 0.0 } + if small { 0.01 } else { 0.0 },
            }
        }).collect();
        let t = two_by_three(&members, Characteristic::BookToMarket).unwrap();
        assert!((t.spread - 0.02).abs() < 1e-9, "{}", t.spread);
        assert!((t.small_minus_big - 0.01).abs() < 1e-9, "{}", t.small_minus_big);
        assert!((two_by_three(&members, Characteristic::Investment).unwrap().spread + 0.02).abs() < 1e-9);
        assert!(two_by_three(&members[..3], Characteristic::BookToMarket).is_none());
        // Without the characteristic sorted on, no member counts.
        assert!(two_by_three(&members, Characteristic::Profitability).is_none());
    }
}

//! A portfolio of assets as a whole: from their returns over the same
//! periods, their covariance; from the weights, the portfolio's expected
//! return, its volatility, its Sharpe ratio, and how much of its risk each
//! asset carries (its weight times its covariance with the portfolio, over
//! the portfolio's volatility: the contributions sum to the volatility).
//! What matters for a fund of funds is the whole, not each fund's own.

/// Each asset's returns over the same periods (rows: assets).
pub struct Returns<'a>(pub &'a [Vec<f64>]);

impl Returns<'_> {
    pub fn means(&self) -> Vec<f64> {
        self.0.iter().map(|r| r.iter().sum::<f64>() / r.len() as f64).collect()
    }

    /// The sample covariance matrix (n − 1).
    pub fn covariance(&self) -> Vec<Vec<f64>> {
        let m = self.means();
        let n = self.0.first().map_or(0, |r| r.len());
        let k = self.0.len();
        let mut c = vec![vec![0.0; k]; k];
        for i in 0..k {
            for j in i..k {
                let s: f64 = (0..n).map(|t| (self.0[i][t] - m[i]) * (self.0[j][t] - m[j])).sum::<f64>() / (n as f64 - 1.0);
                c[i][j] = s;
                c[j][i] = s;
            }
        }
        c
    }
}

/// A portfolio's figures per period (annualize with `annualized`).
#[derive(Clone, Debug, PartialEq)]
pub struct Figures {
    pub mean: f64,
    pub volatility: f64,
    /// Each asset's share of the volatility, summing to it.
    pub contributions: Vec<f64>,
    /// Weighted average of the assets' own volatilities over the
    /// portfolio's: above 1, what diversification bought.
    pub diversification: f64,
}

pub fn figures(weights: &[f64], means: &[f64], cov: &[Vec<f64>]) -> Figures {
    let k = weights.len();
    let sigma_w: Vec<f64> = (0..k).map(|i| (0..k).map(|j| cov[i][j] * weights[j]).sum()).collect();
    let variance: f64 = (0..k).map(|i| weights[i] * sigma_w[i]).sum();
    let volatility = variance.max(0.0).sqrt();
    let contributions = (0..k).map(|i| if volatility > 0.0 { weights[i] * sigma_w[i] / volatility } else { 0.0 }).collect();
    let own: f64 = (0..k).map(|i| weights[i] * cov[i][i].max(0.0).sqrt()).sum();
    Figures {
        mean: weights.iter().zip(means).map(|(w, m)| w * m).sum(),
        volatility,
        contributions,
        diversification: if volatility > 0.0 { own / volatility } else { 0.0 },
    }
}

/// Monthly figures as yearly: the mean times 12, the volatility times √12.
pub fn annualized(f: &Figures) -> Figures {
    let s = 12f64.sqrt();
    Figures { mean: f.mean * 12.0, volatility: f.volatility * s, contributions: f.contributions.iter().map(|c| c * s).collect(), diversification: f.diversification }
}

/// Each pair's correlation, from a covariance matrix.
pub fn correlation(cov: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let sd: Vec<f64> = (0..cov.len()).map(|i| cov[i][i].max(0.0).sqrt()).collect();
    cov.iter().enumerate().map(|(i, row)| row.iter().enumerate()
        .map(|(j, c)| if sd[i] > 0.0 && sd[j] > 0.0 { c / (sd[i] * sd[j]) } else { 0.0 }).collect()).collect()
}

/// The hedge ratio that leaves a long-short position the least variance:
/// short h of `short` against each unit of `long`, h = cov(long, short) /
/// var(short), the slope of long's returns on short's.
pub fn hedge_ratio(long: &[f64], short: &[f64]) -> f64 {
    let rows = vec![long.to_vec(), short.to_vec()];
    let c = Returns(&rows).covariance();
    if c[1][1] > 0.0 { c[0][1] / c[1][1] } else { 0.0 }
}

/// The worst fall from a peak, compounding `returns` (a fraction: 0.3 is
/// a 30% fall).
pub fn max_drawdown(returns: &[f64]) -> f64 {
    let (mut wealth, mut peak, mut worst) = (1.0f64, 1.0f64, 0.0f64);
    for r in returns {
        wealth *= 1.0 + r;
        peak = peak.max(wealth);
        worst = worst.max(1.0 - wealth / peak);
    }
    worst
}

/// A symmetric matrix's eigenvalues, largest first (Jacobi's rotations,
/// 1846: each zeroes the largest off-diagonal entry left, until none is).
pub fn eigenvalues(m: &[Vec<f64>]) -> Vec<f64> {
    let n = m.len();
    let mut a: Vec<Vec<f64>> = m.to_vec();
    for _sweep in 0..100 {
        let off: f64 = (0..n).flat_map(|i| (0..n).filter(move |j| *j != i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        if off < 1e-22 { break }
        for p in 0..n {
            for q in (p + 1)..n {
                if a[p][q].abs() < 1e-300 { continue }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                // The rotation's tangent, the smaller root: stable.
                let t = if theta >= 0.0 { 1.0 } else { -1.0 } / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
            }
        }
    }
    let mut e: Vec<f64> = (0..n).map(|i| a[i][i]).collect();
    e.sort_by(|x, y| y.total_cmp(x));
    e
}

/// The effective number of independent bets in a correlation (or
/// covariance) matrix: (Σλ)² / Σλ² over its eigenvalues. n for n
/// uncorrelated assets of equal risk; 1 when they all move as one.
pub fn effective_bets(m: &[Vec<f64>]) -> f64 {
    let e = eigenvalues(m);
    let (s, s2) = e.iter().fold((0.0, 0.0), |(a, b), x| (a + x, b + x * x));
    if s2 > 0.0 { s * s / s2 } else { 0.0 }
}

/// The Sharpe ratio: return over the risk-free rate, per unit of volatility.
pub fn sharpe(f: &Figures, risk_free: f64) -> f64 {
    if f.volatility > 0.0 { (f.mean - risk_free) / f.volatility } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_assets_that_cancel_diversify_away_their_risk() {
        // Perfectly opposite: half in each leaves no volatility.
        let r = vec![vec![0.02, -0.02, 0.02, -0.02], vec![-0.02, 0.02, -0.02, 0.02]];
        let ret = Returns(&r);
        let f = figures(&[0.5, 0.5], &ret.means(), &ret.covariance());
        assert!(f.volatility.abs() < 1e-12);
        // Perfectly together: no diversification (ratio 1), and the
        // contributions sum to the volatility.
        let r = vec![vec![0.01, 0.03, -0.02, 0.04], vec![0.02, 0.06, -0.04, 0.08]];
        let ret = Returns(&r);
        let f = figures(&[0.5, 0.5], &ret.means(), &ret.covariance());
        assert!((f.diversification - 1.0).abs() < 1e-9);
        assert!((f.contributions.iter().sum::<f64>() - f.volatility).abs() < 1e-12);
        // The second asset is twice as volatile: it carries two thirds.
        assert!((f.contributions[1] / f.volatility - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn hedges_correlations_and_drawdowns() {
        // Long moves twice as much as short: hedge two of short for one of long.
        let short = [0.01, -0.02, 0.03, -0.01, 0.02];
        let long: Vec<f64> = short.iter().map(|r| 2.0 * r + 0.001).collect();
        assert!((hedge_ratio(&long, &short) - 2.0).abs() < 1e-9);
        let rows = vec![long.clone(), short.to_vec()];
        let c = correlation(&Returns(&rows).covariance());
        assert!((c[0][1] - 1.0).abs() < 1e-9 && (c[0][0] - 1.0).abs() < 1e-9);
        // Up 10%, down 50%, up 20%: the worst is the 50%.
        assert!((max_drawdown(&[0.1, -0.5, 0.2]) - 0.5).abs() < 1e-12);
        assert_eq!(max_drawdown(&[0.1, 0.1]), 0.0);
    }

    #[test]
    fn eigenvalues_and_bets() {
        let m = vec![vec![2.0, 1.0, 0.0], vec![1.0, 2.0, 0.0], vec![0.0, 0.0, 5.0]];
        let e = eigenvalues(&m);
        for (got, want) in e.iter().zip([5.0, 3.0, 1.0]) { assert!((got - want).abs() < 1e-9, "{:?}", e) }
        // Uncorrelated: n bets. Perfectly correlated: one.
        let id = vec![vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 0.0], vec![0.0, 0.0, 1.0]];
        assert!((effective_bets(&id) - 3.0).abs() < 1e-9);
        let ones = vec![vec![1.0; 3]; 3];
        assert!((effective_bets(&ones) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sharpe_over_the_risk_free_rate() {
        let f = Figures { mean: 0.10, volatility: 0.20, contributions: vec![], diversification: 1.0 };
        assert!((sharpe(&f, 0.04) - 0.3).abs() < 1e-12);
    }
}

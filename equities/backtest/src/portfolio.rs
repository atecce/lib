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
    fn sharpe_over_the_risk_free_rate() {
        let f = Figures { mean: 0.10, volatility: 0.20, contributions: vec![], diversification: 1.0 };
        assert!((sharpe(&f, 0.04) - 0.3).abs() < 1e-12);
    }
}

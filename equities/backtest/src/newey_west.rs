//! Newey–West standard errors: what a coefficient's or an average's standard
//! error is when the errors are correlated with their own past (returns that
//! overlap, a Fama–MacBeth coefficient series) and their variance changes
//! over time. Newey & West (1987), "A Simple, Positive Semi-Definite,
//! Heteroskedasticity and Autocorrelation Consistent Covariance Matrix",
//! Econometrica 55(3): the autocovariances out to a lag L, each weighted by
//! Bartlett's 1 − j/(L+1), so the estimate is never negative.
//!
//! The lag is the caller's; [`automatic_lags`] gives the usual rule from
//! Newey & West (1994), "Automatic Lag Selection in Covariance Matrix
//! Estimation", Review of Economic Studies 61(4).
//!
//! Sums are divided by T, not T − k: no small-sample correction, as in the
//! 1987 paper.

use stats::regression::{least_squares, Fit};

/// The lag Newey & West (1994) suggest for Bartlett weights with T
/// observations, when nothing better is known: floor(4 (T/100)^(2/9)).
pub fn automatic_lags(t: usize) -> usize {
    (4.0 * (t as f64 / 100.0).powf(2.0 / 9.0)).floor() as usize
}

/// Bartlett's weight for lag j of L: 1 − j/(L+1).
fn bartlett(j: usize, lags: usize) -> f64 {
    1.0 - j as f64 / (lags + 1) as f64
}

/// A series' long-run variance (in the series' units, squared): γ₀ + 2 Σⱼ₌₁ᴸ
/// (1 − j/(L+1)) γⱼ, with γⱼ = (1/T) Σₜ (uₜ − ū)(uₜ₋ⱼ − ū) the j-th sample
/// autocovariance about the mean. T times the variance of the mean, in the
/// limit. With L = 0, the ordinary variance (divided by T). None with fewer
/// than two observations.
pub fn long_run_variance(u: &[f64], lags: usize) -> Option<f64> {
    let t = u.len();
    if t < 2 { return None }
    let m = crate::mean(u);
    let d: Vec<f64> = u.iter().map(|v| v - m).collect();
    let gamma = |j: usize| d[j..].iter().zip(&d).map(|(a, b)| a * b).sum::<f64>() / t as f64;
    Some(gamma(0) + 2.0 * (1..=lags.min(t - 1)).map(|j| bartlett(j, lags) * gamma(j)).sum::<f64>())
}

/// A sample mean with its Newey–West standard error, for testing that an
/// average return, or a Fama–MacBeth coefficient series, is not zero.
#[derive(Clone, Debug, PartialEq)]
pub struct Mean {
    /// In the series' units.
    pub mean: f64,
    /// √(long-run variance / T), in the series' units.
    pub standard_error: f64,
    /// The mean over its standard error.
    pub t_stat: f64,
    pub lags: usize,
}

/// `u`'s mean and its Newey–West standard error with lag `lags`. None with
/// fewer than two observations.
pub fn mean(u: &[f64], lags: usize) -> Option<Mean> {
    let omega = long_run_variance(u, lags)?;
    let mean = crate::mean(u);
    let standard_error = (omega.max(0.0) / u.len() as f64).sqrt();
    Some(Mean { mean, standard_error, t_stat: mean / standard_error, lags })
}

/// A least-squares fit with Newey–West standard errors, in the order of
/// `x`'s columns.
#[derive(Clone, Debug, PartialEq)]
pub struct Regression {
    /// The ordinary least-squares coefficients ([`least_squares`]').
    pub coefficients: Vec<f64>,
    /// Each coefficient's standard error, in its units: the square root of
    /// the diagonal of (X'X)⁻¹ S (X'X)⁻¹.
    pub standard_errors: Vec<f64>,
    /// Each coefficient over its standard error.
    pub t_stats: Vec<f64>,
    pub lags: usize,
}

impl Regression {
    /// As [`Fit`], the coefficients with the Newey–West t-statistics.
    pub fn fit(&self) -> Fit {
        Fit { coefficients: self.coefficients.clone(), t_stats: self.t_stats.clone() }
    }
}

/// `y` on `x` by ordinary least squares (each row the regressors; a constant
/// is one of them, if wanted), with Newey–West standard errors at lag
/// `lags`: (X'X)⁻¹ S (X'X)⁻¹, S = Γ₀ + Σⱼ₌₁ᴸ (1 − j/(L+1)) (Γⱼ + Γⱼ'), Γⱼ =
/// Σₜ xₜeₜ eₜ₋ⱼxₜ₋ⱼ' the scores' j-th autocovariance (eₜ the residuals). With
/// L = 0, White's (1980) heteroskedasticity-consistent errors. None, as
/// [`least_squares`], with no more rows than columns or a singular X'X.
pub fn regression(x: &[Vec<f64>], y: &[f64], lags: usize) -> Option<Regression> {
    let coefficients = least_squares(x, y, 0.0)?.coefficients;
    let k = coefficients.len();
    let inv = inverse(&(0..k).map(|i| (0..k).map(|j| x.iter().map(|r| r[i] * r[j]).sum()).collect()).collect::<Vec<Vec<f64>>>())?;
    // The scores xₜeₜ.
    let scores: Vec<Vec<f64>> = x.iter().zip(y).map(|(r, yv)| {
        let e = yv - r.iter().zip(&coefficients).map(|(a, b)| a * b).sum::<f64>();
        r.iter().map(|v| v * e).collect()
    }).collect();
    let s = score_covariance(&scores, lags);
    let v = sandwich(&inv, &s);
    let standard_errors: Vec<f64> = (0..k).map(|i| v[i][i].max(0.0).sqrt()).collect();
    let t_stats = coefficients.iter().zip(&standard_errors).map(|(c, se)| c / se).collect();
    Some(Regression { coefficients, standard_errors, t_stats, lags })
}

/// S = Γ₀ + Σⱼ (1 − j/(L+1)) (Γⱼ + Γⱼ'), Γⱼ = Σₜ gₜ gₜ₋ⱼ' (not divided by T;
/// the scores' mean is zero by construction, so not taken out).
fn score_covariance(g: &[Vec<f64>], lags: usize) -> Vec<Vec<f64>> {
    let (t, k) = (g.len(), g.first().map_or(0, |r| r.len()));
    let mut s = vec![vec![0.0; k]; k];
    for j in 0..=lags.min(t.saturating_sub(1)) {
        let w = bartlett(j, lags);
        for a in 0..k {
            for b in 0..k {
                let gamma: f64 = (j..t).map(|u| g[u][a] * g[u - j][b]).sum();
                s[a][b] += w * gamma;
                if j > 0 { s[b][a] += w * gamma }
            }
        }
    }
    s
}

/// A B A, for square A and B.
fn sandwich(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let k = a.len();
    let ab: Vec<Vec<f64>> = (0..k).map(|i| (0..k).map(|j| (0..k).map(|m| a[i][m] * b[m][j]).sum()).collect()).collect();
    (0..k).map(|i| (0..k).map(|j| (0..k).map(|m| ab[i][m] * a[m][j]).sum()).collect()).collect()
}

/// A square matrix's inverse by Gauss-Jordan elimination with partial
/// pivoting, None if singular (a pivot under 1e-14, [`least_squares`]'
/// threshold). `least_squares` keeps its (X'X)⁻¹ to itself.
fn inverse(m: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let k = m.len();
    let mut a: Vec<Vec<f64>> = m.iter().enumerate().map(|(i, r)| {
        let mut row = r.clone();
        row.extend((0..k).map(|j| if i == j { 1.0 } else { 0.0 }));
        row
    }).collect();
    for c in 0..k {
        let p = (c..k).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-14 { return None }
        a.swap(c, p);
        let d = a[c][c];
        for v in a[c].iter_mut() { *v /= d }
        let row_c = a[c].clone();
        for r in 0..k {
            if r != c {
                let f = a[r][c];
                for (v, w) in a[r].iter_mut().zip(&row_c) { *v -= f * w }
            }
        }
    }
    Some(a.into_iter().map(|r| r[k..].to_vec()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-12 }

    #[test]
    fn automatic_lags_follow_the_rule() {
        // 4 (T/100)^(2/9): T = 100 gives exactly 4; T = 500, 4 · 5^(2/9) =
        // 4 · 1.4300 = 5.72; T = 1000, 4 · 10^(2/9) = 4 · 1.6681 = 6.67.
        assert_eq!(automatic_lags(100), 4);
        assert_eq!(automatic_lags(500), 5);
        assert_eq!(automatic_lags(1000), 6);
        assert_eq!(automatic_lags(0), 0);
    }

    #[test]
    fn bartlett_weighted_autocovariances_by_hand() {
        // u = 1, −1, 2, 0, −2: mean 0, T = 5.
        // γ₀ = (1 + 1 + 4 + 0 + 4)/5 = 2
        // γ₁ = (−1·1 + 2·−1 + 0·2 + −2·0)/5 = −3/5
        // γ₂ = (2·1 + 0·−1 + −2·2)/5 = −2/5
        // L = 2: weights 2/3, 1/3.
        // Ω = 2 + 2 (2/3 · −3/5 + 1/3 · −2/5) = 2 − 16/15 = 14/15.
        let u = [1.0, -1.0, 2.0, 0.0, -2.0];
        assert!(close(long_run_variance(&u, 2).unwrap(), 14.0 / 15.0));
        // L = 0: γ₀; L = 1: 2 + 2 (1/2 · −3/5) = 7/5.
        assert!(close(long_run_variance(&u, 0).unwrap(), 2.0));
        assert!(close(long_run_variance(&u, 1).unwrap(), 1.4));
        // The mean's standard error: √(Ω/T) = √(14/75).
        let m = mean(&u, 2).unwrap();
        assert!(close(m.mean, 0.0) && close(m.standard_error, (14.0f64 / 75.0).sqrt()));
        // Shifting the series moves the mean, not the variance.
        let shifted: Vec<f64> = u.iter().map(|v| v + 3.0).collect();
        assert!(close(long_run_variance(&shifted, 2).unwrap(), 14.0 / 15.0));
        assert!(close(mean(&shifted, 2).unwrap().t_stat, 3.0 / (14.0f64 / 75.0).sqrt()));
    }

    #[test]
    fn never_negative() {
        // Alternating signs: every odd autocovariance negative, yet with
        // Bartlett's weights the sum stays at or above zero for any lag.
        let u: Vec<f64> = (0..40).map(|i| if i % 2 == 0 { 1.0 } else { -1.0 }).collect();
        for l in 0..60 { assert!(long_run_variance(&u, l).unwrap() >= -1e-12) }
    }

    #[test]
    fn zero_lags_is_white() {
        // x = 0, 1, 2, 3; y = 1, 3, 2, 5. x̄ = 1.5, ȳ = 2.75, Sxx = 5,
        // Sxy = 5.5: slope 1.1, intercept 2.75 − 1.65 = 1.1. Residuals
        // −0.1, 0.8, −1.3, 0.6. White's (HC0) variance of the slope:
        // Σ (x − x̄)² e² / Sxx² = (2.25·0.01 + 0.25·0.64 + 0.25·1.69 +
        // 2.25·0.36)/25 = 1.415/25 = 0.0566.
        let x: Vec<Vec<f64>> = (0..4).map(|i| vec![1.0, i as f64]).collect();
        let y = [1.0, 3.0, 2.0, 5.0];
        let r = regression(&x, &y, 0).unwrap();
        assert!(close(r.coefficients[0], 1.1) && close(r.coefficients[1], 1.1));
        assert!(close(r.standard_errors[1], 0.0566f64.sqrt()));
        assert!(close(r.t_stats[1], 1.1 / 0.0566f64.sqrt()));
        assert_eq!(r.fit().coefficients, r.coefficients);
    }

    #[test]
    fn a_constant_alone_is_the_mean() {
        // Regressing on a constant: X'X = T, S = T Ω, so the variance is Ω/T,
        // the mean's, for any lag.
        let u = [0.3, -0.1, 0.4, 0.2, -0.5, 0.6, 0.1, 0.0, -0.2, 0.7];
        let x: Vec<Vec<f64>> = u.iter().map(|_| vec![1.0]).collect();
        for l in 0..5 {
            let (r, m) = (regression(&x, &u, l).unwrap(), mean(&u, l).unwrap());
            assert!(close(r.coefficients[0], m.mean));
            assert!(close(r.standard_errors[0], m.standard_error));
        }
    }

    #[test]
    fn too_few_or_collinear() {
        assert!(long_run_variance(&[1.0], 0).is_none());
        assert!(mean(&[], 3).is_none());
        let x = vec![vec![1.0, 0.0], vec![1.0, 1.0]];
        assert!(regression(&x, &[1.0, 2.0], 1).is_none());
        // The second column twice the first.
        let x: Vec<Vec<f64>> = (0..6).map(|i| vec![i as f64, 2.0 * i as f64]).collect();
        assert!(regression(&x, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 1).is_none());
    }
}

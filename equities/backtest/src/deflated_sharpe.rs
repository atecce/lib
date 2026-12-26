//! How much a backtest's Sharpe ratio is worth: the probabilistic Sharpe
//! ratio, the chance the true Sharpe beats a benchmark given the sample's
//! length and the returns' skewness and kurtosis (Bailey & López de Prado
//! 2012, "The Sharpe Ratio Efficient Frontier", Journal of Risk 15(2)), and
//! the deflated Sharpe ratio, the same chance against the best Sharpe that N
//! tries of nothing would be expected to show (Bailey & López de Prado
//! 2014, "The Deflated Sharpe Ratio", Journal of Portfolio Management
//! 40(5)).
//!
//! Everything is per period: a daily series gives a daily Sharpe, and the
//! variance of the trials' Sharpes must be in the same unit (divide an
//! annualized variance by the periods in a year). Kurtosis is raw, not
//! excess: 3 for normal returns, as the papers' formulas take it.

use crate::portfolio::{sharpe, Figures};

/// The Euler–Mascheroni constant γ.
pub const EULER_GAMMA: f64 = 0.577_215_664_901_532_9;

/// The standard normal distribution function Φ(x). Abramowitz & Stegun
/// (1964), Handbook of Mathematical Functions, 26.2.17: absolute error
/// below 7.5e-8.
pub fn normal_cdf(x: f64) -> f64 {
    if x.is_nan() { return f64::NAN }
    const P: f64 = 0.231_641_9;
    const B: [f64; 5] = [0.319_381_530, -0.356_563_782, 1.781_477_937, -1.821_255_978, 1.330_274_429];
    let z = x.abs();
    let t = 1.0 / (1.0 + P * z);
    let poly = t * (B[0] + t * (B[1] + t * (B[2] + t * (B[3] + t * B[4]))));
    let upper = (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if x >= 0.0 { 1.0 - upper } else { upper }
}

/// The standard normal quantile Φ⁻¹(p), for p in (0, 1): ±∞ at 0 and 1,
/// NaN outside. Acklam's rational approximation (Peter J. Acklam, "An
/// algorithm for computing the inverse normal cumulative distribution
/// function", 2003): relative error below 1.15e-9.
pub fn normal_quantile(p: f64) -> f64 {
    const A: [f64; 6] = [-3.969683028665376e+01, 2.209460984245205e+02, -2.759285104469687e+02, 1.383577518672690e+02, -3.066479806614716e+01, 2.506628277459239e+00];
    const B: [f64; 5] = [-5.447609879822406e+01, 1.615858368580409e+02, -1.556989798598866e+02, 6.680131188771972e+01, -1.328068155288572e+01];
    const C: [f64; 6] = [-7.784894002430293e-03, -3.223964580411365e-01, -2.400758277161838e+00, -2.549732539343734e+00, 4.374664141464968e+00, 2.938163982698783e+00];
    const D: [f64; 4] = [7.784695709041462e-03, 3.224671290700398e-01, 2.445134137142996e+00, 3.754408661907416e+00];
    const LOW: f64 = 0.02425;
    if !(0.0..=1.0).contains(&p) { return f64::NAN }
    if p == 0.0 { return f64::NEG_INFINITY }
    if p == 1.0 { return f64::INFINITY }
    let tail = |q: f64| {
        let r = (-2.0 * q.ln()).sqrt();
        (((((C[0] * r + C[1]) * r + C[2]) * r + C[3]) * r + C[4]) * r + C[5]) / ((((D[0] * r + D[1]) * r + D[2]) * r + D[3]) * r + 1.0)
    };
    if p < LOW {
        tail(p)
    } else if p > 1.0 - LOW {
        -tail(1.0 - p)
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }
}

/// A return series' first four moments as the papers use them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moments {
    /// Observations, T.
    pub n: usize,
    /// Mean over sample standard deviation (n − 1), per period, net of
    /// nothing: subtract a risk-free rate from the returns first if wanted.
    pub sharpe: f64,
    /// Third central moment over σ³ (population moments, n): 0 if symmetric.
    pub skewness: f64,
    /// Fourth central moment over σ⁴ (population moments, n), raw: 3 for
    /// normal returns.
    pub kurtosis: f64,
}

/// The moments of `returns` (per period). None for fewer than two
/// observations or no variation.
pub fn moments(returns: &[f64]) -> Option<Moments> {
    let n = returns.len();
    if n < 2 { return None }
    let nf = n as f64;
    let mean = returns.iter().sum::<f64>() / nf;
    let (m2, m3, m4) = returns.iter().fold((0.0, 0.0, 0.0), |(a, b, c), r| {
        let d = r - mean;
        (a + d * d, b + d * d * d, c + d * d * d * d)
    });
    let (m2, m3, m4) = (m2 / nf, m3 / nf, m4 / nf);
    if m2 <= 0.0 { return None }
    let volatility = (m2 * nf / (nf - 1.0)).sqrt();
    let f = Figures { mean, volatility, contributions: vec![], diversification: 1.0 };
    Some(Moments { n, sharpe: sharpe(&f, 0.0), skewness: m3 / m2.powf(1.5), kurtosis: m4 / (m2 * m2) })
}

/// The variance of the estimated Sharpe ratio times (T − 1): 1 − γ₃·SR +
/// (γ₄ − 1)/4·SR² (Bailey & López de Prado 2012, from Mertens 2002).
fn sharpe_dispersion(sr: f64, skewness: f64, kurtosis: f64) -> f64 {
    1.0 - skewness * sr + (kurtosis - 1.0) / 4.0 * sr * sr
}

/// The probabilistic Sharpe ratio PSR(SR*): the probability that the true
/// Sharpe ratio exceeds `benchmark`, given an estimated per-period Sharpe
/// `sr` over `t` observations with the returns' skewness and raw kurtosis
/// (Bailey & López de Prado 2012):
/// Φ((SR − SR*)·√(T − 1) / √(1 − γ₃·SR + (γ₄ − 1)/4·SR²)).
pub fn probabilistic_sharpe(sr: f64, benchmark: f64, t: f64, skewness: f64, kurtosis: f64) -> f64 {
    let d = sharpe_dispersion(sr, skewness, kurtosis);
    if d <= 0.0 || t <= 1.0 { return f64::NAN }
    normal_cdf((sr - benchmark) * (t - 1.0).sqrt() / d.sqrt())
}

/// The expected largest Sharpe ratio among `trials` independent trials
/// whose Sharpes are normal around zero with variance `variance` (per
/// period, as the Sharpes): √V·((1 − γ)·Φ⁻¹(1 − 1/N) + γ·Φ⁻¹(1 − 1/(N·e))),
/// γ Euler–Mascheroni (Bailey & López de Prado 2014, eq. 1, with the
/// trials' mean Sharpe zero, the null of no skill). Valid for N ≫ 1; NaN
/// for N ≤ 1.
pub fn expected_max_sharpe(trials: f64, variance: f64) -> f64 {
    if trials <= 1.0 { return f64::NAN }
    variance.sqrt() * ((1.0 - EULER_GAMMA) * normal_quantile(1.0 - 1.0 / trials) + EULER_GAMMA * normal_quantile(1.0 - 1.0 / (trials * std::f64::consts::E)))
}

/// The deflated Sharpe ratio: PSR against the expected maximum Sharpe of
/// `trials` tries of no skill with variance `variance` among their Sharpes
/// (Bailey & López de Prado 2014, eq. 2). The probability that the chosen
/// strategy's true Sharpe is above zero, the selection having been paid for.
pub fn deflated_sharpe(sr: f64, t: f64, skewness: f64, kurtosis: f64, trials: f64, variance: f64) -> f64 {
    probabilistic_sharpe(sr, expected_max_sharpe(trials, variance), t, skewness, kurtosis)
}

/// The minimum track record length: the observations needed for PSR(SR*)
/// to reach `confidence` (e.g. 0.95), PSR solved for T (Bailey & López de
/// Prado 2012): 1 + (1 − γ₃·SR + (γ₄ − 1)/4·SR²)·(Φ⁻¹(confidence) /
/// (SR − SR*))². Infinite when SR does not exceed SR*.
pub fn min_track_record(sr: f64, benchmark: f64, skewness: f64, kurtosis: f64, confidence: f64) -> f64 {
    if sr <= benchmark { return f64::INFINITY }
    let z = normal_quantile(confidence) / (sr - benchmark);
    1.0 + sharpe_dispersion(sr, skewness, kurtosis) * z * z
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_distribution_and_its_inverse() {
        assert!((normal_cdf(0.0) - 0.5).abs() < 7.5e-8);
        // Φ(1.96) = 0.9750021048517795; Φ(−1.96) by symmetry.
        assert!((normal_cdf(1.96) - 0.975_002_104_851_779_5).abs() < 7.5e-8);
        assert!((normal_cdf(-1.96) - 0.024_997_895_148_220_5).abs() < 7.5e-8);
        assert!((normal_quantile(0.5)).abs() < 1e-12);
        // Φ⁻¹(0.975) = 1.959963984540054.
        assert!((normal_quantile(0.975) - 1.959_963_984_540_054).abs() < 1.15e-9 * 1.96);
        assert!((normal_quantile(0.025) + 1.959_963_984_540_054).abs() < 1.15e-9 * 1.96);
        // Round trips, through all three regions of the inverse.
        for p in [1e-6, 0.001, 0.01, 0.02425, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 0.999, 1.0 - 1e-6] {
            assert!((normal_cdf(normal_quantile(p)) - p).abs() < 1e-7, "{p}");
        }
        assert_eq!(normal_quantile(0.0), f64::NEG_INFINITY);
        assert!(normal_quantile(1.5).is_nan());
    }

    #[test]
    fn moments_of_a_symmetric_series() {
        // ±1 alternating around 0.5: no skew; every deviation is 1, so the
        // raw kurtosis is 1; the sample sd is √(4/3) for four observations.
        let m = moments(&[1.5, -0.5, 1.5, -0.5]).unwrap();
        assert_eq!(m.n, 4);
        assert!(m.skewness.abs() < 1e-12);
        assert!((m.kurtosis - 1.0).abs() < 1e-12);
        assert!((m.sharpe - 0.5 / (4.0f64 / 3.0).sqrt()).abs() < 1e-12);
        // One outlier skews right.
        assert!(moments(&[0.0, 0.0, 0.0, 0.0, 1.0]).unwrap().skewness > 0.0);
        assert!(moments(&[1.0, 1.0]).is_none());
    }

    #[test]
    fn psr_under_normal_returns() {
        // Skew 0, kurtosis 3: Φ((SR − SR*)·√(T − 1)/√(1 + SR²/2)).
        // SR = 0.1, SR* = 0, T = 1 + 1.96²·1.005/0.01: the z is 1.96.
        let sr: f64 = 0.1;
        let t = 1.0 + 1.96f64.powi(2) * (1.0 + sr * sr / 2.0) / (sr * sr);
        assert!((probabilistic_sharpe(sr, 0.0, t, 0.0, 3.0) - normal_cdf(1.96)).abs() < 1e-12);
        // Equal to the benchmark: one half, whatever the moments.
        assert!((probabilistic_sharpe(0.2, 0.2, 500.0, -1.0, 6.0) - 0.5).abs() < 7.5e-8);
        // Negative skew and fat tails widen the estimate: less confidence.
        assert!(probabilistic_sharpe(0.1, 0.0, 500.0, -1.0, 6.0) < probabilistic_sharpe(0.1, 0.0, 500.0, 0.0, 3.0));
    }

    #[test]
    fn min_track_record_is_psr_solved_for_t() {
        let (sr, skew, kurt) = (0.08, -0.5, 5.0);
        let t = min_track_record(sr, 0.0, skew, kurt, 0.95);
        assert!((probabilistic_sharpe(sr, 0.0, t, skew, kurt) - 0.95).abs() < 1e-7);
        assert_eq!(min_track_record(0.0, 0.1, 0.0, 3.0, 0.95), f64::INFINITY);
    }

    #[test]
    fn expected_max_grows_with_trials_and_scales_with_sd() {
        let e10 = expected_max_sharpe(10.0, 1.0);
        let e100 = expected_max_sharpe(100.0, 1.0);
        assert!(e100 > e10 && e10 > 0.0);
        assert!((expected_max_sharpe(100.0, 4.0) - 2.0 * e100).abs() < 1e-12);
        assert!(expected_max_sharpe(1.0, 1.0).is_nan());
    }

    #[test]
    fn the_deflated_sharpe_papers_example() {
        // Bailey & López de Prado (2014), "A numerical example", pp. 9–10 of
        // the July 31, 2014 version (davidhbailey.com/dhbpapers/
        // deflated-sharpe.pdf): N = 100, V = 1/2 annualized, T = 1250 daily
        // observations (250 a year), γ₃ = −3, γ₄ = 10, annualized SR 2.5.
        // The paper: SR₀ ≈ 0.1132 non-annualized, DSR = 0.9004 (computed
        // with SR₀ rounded to 0.1132); N = 46 gives 0.9505; with normal
        // returns (γ₃ = 0, γ₄ = 3), N = 88 gives 0.9505.
        let per_year: f64 = 250.0;
        let v = 0.5 / per_year;
        let sr = 2.5 / per_year.sqrt();
        assert!((expected_max_sharpe(100.0, v) - 0.1132).abs() < 5e-5);
        assert!((deflated_sharpe(sr, 1250.0, -3.0, 10.0, 100.0, v) - 0.9004).abs() < 5e-4);
        assert!((deflated_sharpe(sr, 1250.0, -3.0, 10.0, 46.0, v) - 0.9505).abs() < 5e-4);
        assert!((deflated_sharpe(sr, 1250.0, 0.0, 3.0, 88.0, v) - 0.9505).abs() < 5e-4);
    }
}

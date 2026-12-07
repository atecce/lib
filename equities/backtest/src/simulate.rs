//! What a portfolio's history allows for its future: paths drawn two ways.
//!
//! - [`monte_carlo`]: from the assets' estimated means and covariance, each
//!   period's returns jointly normal (correlated through the covariance's
//!   Cholesky factor). It keeps the correlations and nothing else: no fat
//!   tails, no runs.
//! - [`bootstrap`]: from the portfolio's own history, blocks of consecutive
//!   periods drawn with replacement (Künsch, 1989). It keeps the tails and
//!   the short runs the history had, and can't show what it never did.
//!
//! Both return each path's compounded return over `periods`; both are
//! seeded, so a run repeats.

/// A small, seeded generator (xorshift64*, Vigna 2016) and normals from it
/// (Box–Muller): enough for simulation, no dependency.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Uniform on (0, 1).
    pub fn uniform(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    pub fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
    }

    /// An index below `n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.uniform() * n as f64) as usize % n.max(1)
    }
}

/// The lower-triangular L with L Lᵀ = `cov`; None unless positive definite.
pub fn cholesky(cov: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = cov.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let s: f64 = (0..j).map(|k| l[i][k] * l[j][k]).sum();
            if i == j {
                let d = cov[i][i] - s;
                if d <= 0.0 {
                    return None;
                }
                l[i][j] = d.sqrt();
            } else {
                l[i][j] = (cov[i][j] - s) / l[j][j];
            }
        }
    }
    Some(l)
}

/// `paths` compounded returns over `periods`, of a portfolio of `weights`
/// (negative: short) on assets whose returns each period are jointly normal
/// with `means` and `cov`. None if `cov` isn't positive definite.
pub fn monte_carlo(weights: &[f64], means: &[f64], cov: &[Vec<f64>], periods: usize, paths: usize, seed: u64) -> Option<Vec<f64>> {
    let l = cholesky(cov)?;
    let n = means.len();
    let mut rng = Rng::new(seed);
    let mut z = vec![0.0; n];
    Some((0..paths).map(|_| {
        let mut wealth = 1.0;
        for _ in 0..periods {
            for x in z.iter_mut() {
                *x = rng.normal();
            }
            let r: f64 = (0..n).map(|i| weights[i] * (means[i] + (0..=i).map(|k| l[i][k] * z[k]).sum::<f64>())).sum();
            wealth *= 1.0 + r;
        }
        wealth - 1.0
    }).collect())
}

/// `paths` compounded returns over `periods`, each path the history's
/// `returns` resampled in blocks of `block` consecutive periods.
pub fn bootstrap(returns: &[f64], periods: usize, paths: usize, block: usize, seed: u64) -> Vec<f64> {
    if returns.is_empty() {
        return vec![0.0; paths];
    }
    let block = block.clamp(1, returns.len());
    let mut rng = Rng::new(seed);
    (0..paths).map(|_| {
        let mut wealth = 1.0;
        let mut drawn = 0;
        while drawn < periods {
            let start = rng.below(returns.len() - block + 1);
            for r in &returns[start..start + block] {
                if drawn == periods { break }
                wealth *= 1.0 + r;
                drawn += 1;
            }
        }
        wealth - 1.0
    }).collect()
}

/// The `q` quantile (0 to 1) of `values`, by linear interpolation.
pub fn quantile(values: &[f64], q: f64) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        return f64::NAN;
    }
    let pos = q.clamp(0.0, 1.0) * (v.len() - 1) as f64;
    let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
    v[lo] + (v[hi] - v[lo]) * (pos - lo as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cholesky_rebuilds_the_covariance() {
        let cov = vec![vec![4.0, 2.0, 0.6], vec![2.0, 2.0, 0.5], vec![0.6, 0.5, 1.0]];
        let l = cholesky(&cov).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                let back: f64 = (0..3).map(|k| l[i][k] * l[j][k]).sum();
                assert!((back - cov[i][j]).abs() < 1e-12);
            }
        }
        assert!(cholesky(&[vec![1.0, 2.0], vec![2.0, 1.0]]).is_none());
    }

    #[test]
    fn normals_have_the_moments() {
        let mut rng = Rng::new(7);
        let x: Vec<f64> = (0..200_000).map(|_| rng.normal()).collect();
        let m = x.iter().sum::<f64>() / x.len() as f64;
        let v = x.iter().map(|a| (a - m).powi(2)).sum::<f64>() / x.len() as f64;
        assert!(m.abs() < 0.01 && (v - 1.0).abs() < 0.01, "{} {}", m, v);
    }

    #[test]
    fn a_perfect_hedge_simulates_to_its_drift() {
        // Two assets moving together exactly, long one, short the other:
        // only the difference in means is left, every path alike.
        let cov = vec![vec![0.04, 0.04], vec![0.04, 0.04 + 1e-12]];
        let paths = monte_carlo(&[1.0, -1.0], &[0.01, 0.0], &cov, 12, 50, 1).unwrap();
        let expected = 1.01f64.powi(12) - 1.0;
        assert!(paths.iter().all(|p| (p - expected).abs() < 1e-3), "{:?}", &paths[..3]);
    }

    #[test]
    fn bootstrap_resamples_what_happened() {
        // A history of +1% every period: every path compounds it.
        let paths = bootstrap(&[0.01; 30], 12, 20, 3, 3);
        assert!(paths.iter().all(|p| (p - (1.01f64.powi(12) - 1.0)).abs() < 1e-12));
        assert!((quantile(&[1.0, 2.0, 3.0, 4.0], 0.5) - 2.5).abs() < 1e-12);
    }
}

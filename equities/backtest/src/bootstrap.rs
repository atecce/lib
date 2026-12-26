//! How sure a statistic of returns is: the bootstrap, for series whose days
//! aren't independent.
//!
//! A statistic (a mean return, a Sharpe ratio, a serial correlation) is
//! recomputed on many resamples of the series; the spread of the recomputed
//! values stands in for the statistic's sampling distribution. Three ways to
//! resample:
//!
//! - [`Scheme::Iid`]: days drawn one at a time with replacement (Efron,
//!   1979, Annals of Statistics 7(1)). Right when days are independent;
//!   it breaks volatility clusters and serial correlation, so for returns
//!   it usually understates the uncertainty.
//! - [`Scheme::MovingBlock`]: blocks of `block` consecutive days, each block
//!   starting anywhere a whole block fits, joined until the series' length
//!   is reached (Künsch, 1989, Annals of Statistics 17(3)). Keeps the
//!   dependence within a block.
//! - [`Scheme::Stationary`]: blocks of random length, geometric with mean
//!   `mean_block` days, each starting anywhere and wrapping past the end to
//!   the start (Politis and Romano, 1994, JASA 89(428)). The resampled
//!   series is stationary, and the result is less sensitive to the block
//!   length than the moving-block bootstrap's.
//!
//! Every resample has the series' length. Everything is seeded (the crate's
//! [`Rng`]), so a run repeats exactly.

use crate::simulate::{quantile, Rng};

/// How a series is resampled. Block lengths are in observations (days, for
/// daily returns).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scheme {
    /// One observation at a time, with replacement.
    Iid,
    /// Blocks of `block` consecutive observations (clamped to 1..=n).
    MovingBlock { block: usize },
    /// Blocks of geometric length with mean `mean_block` (at least 1),
    /// wrapping around the series' end.
    Stationary { mean_block: f64 },
}

/// One block of a resample: `len` observations from `start` on (modulo the
/// series' length, for the stationary bootstrap).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub start: usize,
    pub len: usize,
}

/// The blocks of one resample of a series of length `n`, in order; their
/// lengths add up to `n` (the last block is cut short to fit). Iid draws are
/// blocks of length 1.
pub fn blocks(n: usize, scheme: Scheme, rng: &mut Rng) -> Vec<Block> {
    let mut out = Vec::new();
    let mut drawn = 0;
    while drawn < n {
        let (start, len) = match scheme {
            Scheme::Iid => (rng.below(n), 1),
            Scheme::MovingBlock { block } => {
                let b = block.clamp(1, n);
                (rng.below(n - b + 1), b)
            }
            Scheme::Stationary { mean_block } => (rng.below(n), geometric(1.0 / mean_block.max(1.0), rng)),
        };
        let len = len.min(n - drawn);
        out.push(Block { start, len });
        drawn += len;
    }
    out
}

/// A length on 1, 2, 3, ... with P(L = k) = (1 − p)^(k−1) p, mean 1/p: the
/// stationary bootstrap's block length, by inversion of a uniform.
fn geometric(p: f64, rng: &mut Rng) -> usize {
    if p >= 1.0 {
        return 1;
    }
    1 + (rng.uniform().ln() / (1.0 - p).ln()).floor() as usize
}

/// The positions in the series that one resample takes, in order.
pub fn indices(n: usize, scheme: Scheme, rng: &mut Rng) -> Vec<usize> {
    blocks(n, scheme, rng).into_iter().flat_map(|b| (b.start..b.start + b.len).map(move |i| i % n)).collect()
}

/// One resample of `x`, as long as `x`.
pub fn resample(x: &[f64], scheme: Scheme, rng: &mut Rng) -> Vec<f64> {
    indices(x.len(), scheme, rng).into_iter().map(|i| x[i]).collect()
}

/// A statistic on the series and on each of its resamples.
#[derive(Clone, Debug)]
pub struct Bootstrap {
    /// The statistic on the series itself.
    pub estimate: f64,
    /// The statistic on each resample, in the order drawn.
    pub replicates: Vec<f64>,
}

impl Bootstrap {
    /// The bootstrap standard error: the replicates' standard deviation
    /// (divisor B − 1), in the statistic's units.
    pub fn standard_error(&self) -> f64 {
        let b = self.replicates.len();
        if b < 2 {
            return f64::NAN;
        }
        let m = crate::mean(&self.replicates);
        (self.replicates.iter().map(|r| (r - m).powi(2)).sum::<f64>() / (b - 1) as f64).sqrt()
    }

    /// The percentile interval at `level` (e.g. 0.95): the replicates'
    /// (1 − level)/2 and (1 + level)/2 quantiles (Efron and Tibshirani, 1993,
    /// An Introduction to the Bootstrap, ch. 13).
    pub fn percentile_interval(&self, level: f64) -> (f64, f64) {
        let tail = (1.0 - level.clamp(0.0, 1.0)) / 2.0;
        (quantile(&self.replicates, tail), quantile(&self.replicates, 1.0 - tail))
    }
}

/// `statistic` on `x` and on `replications` resamples of it by `scheme`,
/// seeded by `seed`: the same arguments give the same replicates.
pub fn bootstrap(x: &[f64], statistic: impl Fn(&[f64]) -> f64, scheme: Scheme, replications: usize, seed: u64) -> Bootstrap {
    let estimate = statistic(x);
    if x.is_empty() {
        return Bootstrap { estimate, replicates: Vec::new() };
    }
    let mut rng = Rng::new(seed);
    let mut buf = Vec::with_capacity(x.len());
    let replicates = (0..replications).map(|_| {
        buf.clear();
        buf.extend(indices(x.len(), scheme, &mut rng).into_iter().map(|i| x[i]));
        statistic(&buf)
    }).collect();
    Bootstrap { estimate, replicates }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mean;

    fn sd(x: &[f64]) -> f64 {
        let m = mean(x);
        (x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (x.len() - 1) as f64).sqrt()
    }

    fn normals(n: usize, seed: u64) -> Vec<f64> {
        let mut rng = Rng::new(seed);
        (0..n).map(|_| rng.normal()).collect()
    }

    /// x_t = φ x_{t−1} + e_t, e_t standard normal, started at 0.
    fn ar1(n: usize, phi: f64, seed: u64) -> Vec<f64> {
        let mut rng = Rng::new(seed);
        let mut x = 0.0;
        (0..n).map(|_| { x = phi * x + rng.normal(); x }).collect()
    }

    const SCHEMES: [Scheme; 3] = [Scheme::Iid, Scheme::MovingBlock { block: 7 }, Scheme::Stationary { mean_block: 7.0 }];

    #[test]
    fn a_seed_repeats_and_another_differs() {
        let x = normals(100, 3);
        for scheme in SCHEMES {
            let a = bootstrap(&x, mean, scheme, 50, 11);
            let b = bootstrap(&x, mean, scheme, 50, 11);
            let c = bootstrap(&x, mean, scheme, 50, 12);
            assert_eq!(a.replicates, b.replicates);
            assert_ne!(a.replicates, c.replicates);
            assert_eq!(a.estimate, mean(&x));
        }
    }

    #[test]
    fn resamples_keep_the_length_and_take_runs() {
        let mut rng = Rng::new(5);
        for n in [1, 2, 10, 101] {
            for scheme in SCHEMES {
                for _ in 0..200 {
                    let bs = blocks(n, scheme, &mut rng);
                    assert_eq!(bs.iter().map(|b| b.len).sum::<usize>(), n);
                    for b in &bs {
                        assert!(b.start < n && b.len >= 1);
                        match scheme {
                            Scheme::Iid => assert_eq!(b.len, 1),
                            // Whole blocks fit without wrapping; only the last may be cut short.
                            Scheme::MovingBlock { block } => assert!(b.start + b.len <= n && b.len <= block),
                            Scheme::Stationary { .. } => {}
                        }
                    }
                    // The indices are the blocks' runs, wrapping modulo n.
                    let mut rng2 = Rng::new(9);
                    let ix = indices(n, scheme, &mut rng2);
                    let mut rng3 = Rng::new(9);
                    let expect: Vec<usize> = blocks(n, scheme, &mut rng3).iter().flat_map(|b| (0..b.len).map(move |k| (b.start + k) % n)).collect();
                    assert_eq!(ix, expect);
                    assert_eq!(ix.len(), n);
                }
            }
        }
    }

    #[test]
    fn stationary_blocks_wrap() {
        // With mean length 50 on a series of 10, some block must run past the end.
        let mut rng = Rng::new(1);
        let wrapped = (0..100).any(|_| blocks(10, Scheme::Stationary { mean_block: 50.0 }, &mut rng).iter().any(|b| b.start + b.len > 10));
        assert!(wrapped);
    }

    #[test]
    fn a_block_as_long_as_the_series_is_the_series() {
        let x = normals(40, 8);
        let mut rng = Rng::new(2);
        for _ in 0..20 {
            assert_eq!(resample(&x, Scheme::MovingBlock { block: 40 }, &mut rng), x);
            assert_eq!(resample(&x, Scheme::MovingBlock { block: 400 }, &mut rng), x);
        }
    }

    #[test]
    fn geometric_lengths_have_mean_one_over_p() {
        // Geometric with p = 0.1: mean 10, sd sqrt(1 − p)/p ≈ 9.49. Over
        // 20,000 draws the sample mean's sd is ≈ 0.067; 0.4 is 6 of them.
        let mut rng = Rng::new(4);
        let draws: Vec<f64> = (0..20_000).map(|_| geometric(0.1, &mut rng) as f64).collect();
        assert!((mean(&draws) - 10.0).abs() < 0.4, "{}", mean(&draws));
        assert!(draws.iter().all(|&l| l >= 1.0));
        assert_eq!(geometric(1.0, &mut rng), 1);
    }

    #[test]
    fn the_standard_error_of_an_iid_mean_is_s_over_root_n() {
        // For the iid bootstrap the replicates' variance of the mean is, in
        // expectation, the plug-in variance over n: ((n − 1)/n) s²/n, within
        // 0.25% of s²/n at n = 200. With B = 2,000 replicates of a normal
        // series the standard error itself is estimated with relative sd
        // ≈ 1/sqrt(2B) ≈ 1.6%; 8% allows five of those.
        let n = 200;
        let x = normals(n, 21);
        let target = sd(&x) / (n as f64).sqrt();
        let iid = bootstrap(&x, mean, Scheme::Iid, 2_000, 1).standard_error();
        assert!((iid / target - 1.0).abs() < 0.08, "iid {iid} vs {target}");
        // Block resampling of independent data aims at the same quantity, but
        // with a downward bias from underweighting the series' ends (Künsch
        // 1989), of order b/n = 5% here at b = 10; 15% allows it plus noise.
        for scheme in [Scheme::MovingBlock { block: 10 }, Scheme::Stationary { mean_block: 10.0 }] {
            let se = bootstrap(&x, mean, scheme, 2_000, 1).standard_error();
            assert!((se / target - 1.0).abs() < 0.15, "{scheme:?} {se} vs {target}");
        }
    }

    #[test]
    fn blocks_see_the_dependence_iid_draws_miss() {
        // AR(1) with φ = 0.5: the mean's long-run variance over its iid
        // variance is (1 + φ)/(1 − φ) = 3, so a block bootstrap's standard
        // error should be ≈ sqrt(3) ≈ 1.73 times the iid one. Blocks of 20
        // lose some of it (bias of order 1/b, ≈ 7% of the variance here),
        // so require the ratio above 1.4 and the iid one near s/sqrt(n).
        let n = 2_000;
        let x = ar1(n, 0.5, 31);
        let iid = bootstrap(&x, mean, Scheme::Iid, 1_000, 2).standard_error();
        assert!((iid / (sd(&x) / (n as f64).sqrt()) - 1.0).abs() < 0.1);
        for scheme in [Scheme::MovingBlock { block: 20 }, Scheme::Stationary { mean_block: 20.0 }] {
            let se = bootstrap(&x, mean, scheme, 1_000, 2).standard_error();
            assert!(se / iid > 1.4 && se / iid < 2.1, "{scheme:?} ratio {}", se / iid);
        }
    }

    #[test]
    fn percentile_intervals_nest_around_the_estimate() {
        let x = normals(250, 41);
        for scheme in SCHEMES {
            let bs = bootstrap(&x, mean, scheme, 2_000, 3);
            let (lo90, hi90) = bs.percentile_interval(0.90);
            let (lo99, hi99) = bs.percentile_interval(0.99);
            assert!(lo99 <= lo90 && lo90 < bs.estimate && bs.estimate < hi90 && hi90 <= hi99, "{scheme:?}");
            // For a near-normal statistic the 90% interval is ≈ ±1.645 standard
            // errors wide; allow 20% for quantile noise and block bias.
            let width = (hi90 - lo90) / (2.0 * 1.645 * bs.standard_error());
            assert!((width - 1.0).abs() < 0.2, "{scheme:?} {width}");
        }
    }

    #[test]
    fn empty_and_degenerate_series() {
        let bs = bootstrap(&[], mean, Scheme::Iid, 10, 1);
        assert!(bs.replicates.is_empty() && bs.standard_error().is_nan());
        let bs = bootstrap(&[2.5; 30], mean, Scheme::Stationary { mean_block: 5.0 }, 100, 1);
        assert_eq!(bs.standard_error(), 0.0);
        assert_eq!(bs.percentile_interval(0.95), (2.5, 2.5));
    }
}

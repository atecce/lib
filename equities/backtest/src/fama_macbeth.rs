//! Fama and MacBeth's cross-sectional regressions (Fama and MacBeth, 1973,
//! "Risk, Return, and Equilibrium: Empirical Tests", Journal of Political
//! Economy 81(3)): each period, the cross-section of the companies' returns
//! over the next period regressed, by least squares with an intercept, on
//! their characteristics at the period's start; the coefficients' average
//! over the periods is the premium a unit of each characteristic earned, and
//! the periods' scatter of it its standard error.
//!
//! The standard error is the plain one, the period estimates' standard
//! deviation over √T: it takes the estimates as independent from period to
//! period. Where they aren't (overlapping returns, persistent
//! characteristics), a Newey–West correction belongs on the per-period
//! series, which [`FamaMacBeth::series`] keeps for that; none is applied
//! here.
//!
//! The data are the caller's: a period is a list of (regressors, return)
//! observations, from wherever. [`observations`] makes one from a month's
//! [`Member`]s and the characteristics chosen.

use equities::characteristics::Characteristic;

use crate::factors::Member;

/// The regressions' result. Coefficients are in the order intercept first,
/// then the regressors in the order the observations give them; units are
/// the return's per unit of the regressor (the intercept's, the return's).
#[derive(Clone, Debug, PartialEq)]
pub struct FamaMacBeth {
    /// Each coefficient's average over the periods regressed: γ̄ = Σ γ_t / T.
    pub coefficients: Vec<f64>,
    /// Each average's standard error: s(γ) / √T, with s(γ)² the period
    /// estimates' sample variance, Σ (γ_t − γ̄)² / (T − 1). NaN with one
    /// period.
    pub standard_errors: Vec<f64>,
    /// Each average over its standard error.
    pub t_stats: Vec<f64>,
    /// T: the periods regressed.
    pub periods: usize,
    /// The periods left out: too few observations for the regressors (no
    /// more than the intercept and regressors), or regressors that don't
    /// vary enough to separate (a singular X'X).
    pub skipped: usize,
    /// The observations a regressed period had, on average.
    pub mean_cross_section: f64,
    /// Each regressed period's coefficients (intercept first), in the
    /// periods' order: the series a Newey–West (or any other) standard error
    /// is computed from.
    pub series: Vec<Vec<f64>>,
    /// The index, among the periods given, of each one in `series`.
    pub regressed: Vec<usize>,
}

/// Why the regressions couldn't be run.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// An observation with a different number of regressors than the first
    /// one's: the periods' `period`th, its `row`th.
    Ragged { period: usize, row: usize, expected: usize, found: usize },
    /// No period could be regressed (`skipped` of them, all).
    NoPeriods { skipped: usize },
}

/// Fama–MacBeth over `periods`, each a list of (regressors, next-period
/// return) observations; an intercept is added. Observations with a value
/// that isn't finite are left out of their period. Every observation must
/// have as many regressors as the first one (else `Error::Ragged`).
pub fn fama_macbeth<P: AsRef<[(Vec<f64>, f64)]>>(periods: &[P]) -> Result<FamaMacBeth, Error> {
    let k = periods.iter().flat_map(|p| p.as_ref().first()).map(|(x, _)| x.len()).next();
    let Some(k) = k else { return Err(Error::NoPeriods { skipped: periods.len() }) };
    let (mut series, mut regressed, mut sizes, mut skipped) = (Vec::new(), Vec::new(), Vec::new(), 0);
    for (t, period) in periods.iter().enumerate() {
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for (row, (regressors, r)) in period.as_ref().iter().enumerate() {
            if regressors.len() != k {
                return Err(Error::Ragged { period: t, row, expected: k, found: regressors.len() });
            }
            if !r.is_finite() || regressors.iter().any(|v| !v.is_finite()) { continue }
            x.push(std::iter::once(1.0).chain(regressors.iter().copied()).collect::<Vec<f64>>());
            y.push(*r);
        }
        match stats::regression::least_squares(&x, &y, 0.0) {
            Some(fit) => {
                series.push(fit.coefficients);
                regressed.push(t);
                sizes.push(y.len());
            }
            None => skipped += 1,
        }
    }
    let periods = series.len();
    if periods == 0 { return Err(Error::NoPeriods { skipped }) }
    let n = periods as f64;
    let coefficients: Vec<f64> = (0..=k).map(|j| series.iter().map(|g| g[j]).sum::<f64>() / n).collect();
    let standard_errors: Vec<f64> = (0..=k).map(|j| {
        let variance = series.iter().map(|g| (g[j] - coefficients[j]).powi(2)).sum::<f64>() / (n - 1.0);
        (variance / n).sqrt()
    }).collect();
    let t_stats = coefficients.iter().zip(&standard_errors).map(|(c, s)| c / s).collect();
    let mean_cross_section = sizes.iter().sum::<usize>() as f64 / n;
    Ok(FamaMacBeth { coefficients, standard_errors, t_stats, periods, skipped, mean_cross_section, series, regressed })
}

/// A period's observations from its members: each one's characteristics
/// `on`, in that order, and its next return; members missing any of them
/// are left out.
pub fn observations(members: &[Member], on: &[Characteristic]) -> Vec<(Vec<f64>, f64)> {
    members.iter().filter_map(|m| {
        let x: Option<Vec<f64>> = on.iter().map(|&c| m.characteristics.get(c)).collect();
        Some((x?, m.next_return))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use equities::characteristics::Characteristics;

    fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-12 }

    /// Returns exactly 0.01 + 0.5x every period: the averages are those,
    /// the standard errors zero.
    #[test]
    fn recovers_an_exact_line() {
        let periods: Vec<Vec<(Vec<f64>, f64)>> = (0..5).map(|t| {
            (0..10).map(|i| { let x = (i + t) as f64; (vec![x], 0.01 + 0.5 * x) }).collect()
        }).collect();
        let f = fama_macbeth(&periods).unwrap();
        assert!(close(f.coefficients[0], 0.01) && close(f.coefficients[1], 0.5), "{:?}", f.coefficients);
        assert!(f.standard_errors.iter().all(|s| *s < 1e-12), "{:?}", f.standard_errors);
        assert_eq!((f.periods, f.skipped, f.mean_cross_section), (5, 0, 10.0));
        assert_eq!(f.series.len(), 5);
        assert_eq!(f.regressed, vec![0, 1, 2, 3, 4]);
    }

    /// Four periods, x = 0, 1, 2, 3, returns a_t + b_t·x + ε with
    /// a = (1.0, 1.2, 0.8, 1.0), b = (2, 3, 1, 2) and ε = 0.1·(1, −1, −1, 1),
    /// which sums to zero and is orthogonal to x, so each period's fit is
    /// (a_t, b_t) exactly. By hand:
    ///   ā = 1, deviations (0, 0.2, −0.2, 0): s² = 0.08/3, SE = √(0.08/3)/2
    ///     = √(0.02/3) = 1/√150, t = √150 = 5√6;
    ///   b̄ = 2, deviations (0, 1, −1, 0): s² = 2/3, SE = √(2/3)/2 = 1/√6,
    ///     t = 2√6.
    #[test]
    fn averages_and_standard_errors_by_hand() {
        let (a, b, e) = ([1.0, 1.2, 0.8, 1.0], [2.0, 3.0, 1.0, 2.0], [0.1, -0.1, -0.1, 0.1]);
        let periods: Vec<Vec<(Vec<f64>, f64)>> = (0..4).map(|t| {
            (0..4).map(|i| { let x = i as f64; (vec![x], a[t] + b[t] * x + e[i]) }).collect()
        }).collect();
        let f = fama_macbeth(&periods).unwrap();
        for (t, g) in f.series.iter().enumerate() {
            assert!(close(g[0], a[t]) && close(g[1], b[t]), "{t}: {g:?}");
        }
        assert!(close(f.coefficients[0], 1.0) && close(f.coefficients[1], 2.0));
        assert!(close(f.standard_errors[0], 1.0 / 150f64.sqrt()), "{}", f.standard_errors[0]);
        assert!(close(f.standard_errors[1], 1.0 / 6f64.sqrt()), "{}", f.standard_errors[1]);
        assert!((f.t_stats[0] - 5.0 * 6f64.sqrt()).abs() < 1e-9, "{}", f.t_stats[0]);
        assert!((f.t_stats[1] - 2.0 * 6f64.sqrt()).abs() < 1e-9, "{}", f.t_stats[1]);
    }

    /// A period of two observations (no more than intercept and slope), one
    /// where x doesn't vary, and one whose only extra row isn't finite are
    /// skipped and counted; the rest average as before.
    #[test]
    fn skips_and_counts_periods() {
        let line = |n: usize| -> Vec<(Vec<f64>, f64)> { (0..n).map(|i| (vec![i as f64], 1.0 + 2.0 * i as f64)).collect() };
        let mut not_finite = line(2);
        not_finite.push((vec![f64::NAN], 3.0));
        let periods = vec![line(5), line(2), vec![(vec![1.0], 1.0), (vec![1.0], 2.0), (vec![1.0], 3.0)], line(3), not_finite];
        let f = fama_macbeth(&periods).unwrap();
        assert_eq!((f.periods, f.skipped), (2, 3));
        assert_eq!(f.regressed, vec![0, 3]);
        assert!(close(f.mean_cross_section, 4.0));
        assert!(close(f.coefficients[0], 1.0) && close(f.coefficients[1], 2.0));
        // Nothing to regress.
        assert_eq!(fama_macbeth(&periods[1..3]), Err(Error::NoPeriods { skipped: 2 }));
        assert_eq!(fama_macbeth::<Vec<(Vec<f64>, f64)>>(&[]), Err(Error::NoPeriods { skipped: 0 }));
    }

    #[test]
    fn refuses_ragged_rows() {
        let periods = vec![vec![(vec![1.0, 2.0], 0.1), (vec![2.0, 1.0], 0.2)], vec![(vec![1.0, 2.0], 0.1), (vec![3.0], 0.3)]];
        assert_eq!(fama_macbeth(&periods), Err(Error::Ragged { period: 1, row: 1, expected: 2, found: 1 }));
    }

    /// Members' book-to-market and size; returns exactly 0.01 + 0.02·B/M −
    /// 0.001·size. A member without a book-to-market is left out.
    #[test]
    fn from_members() {
        let months: Vec<Vec<Member>> = (0..3).map(|t| {
            let mut members: Vec<Member> = (0..8).map(|i| {
                let (btm, size) = (0.1 * (i + t) as f64, ((i * 7 + t) % 5) as f64);
                Member {
                    characteristics: Characteristics { size: Some(size), book_to_market: Some(btm), ..Default::default() },
                    next_return: 0.01 + 0.02 * btm - 0.001 * size,
                }
            }).collect();
            members.push(Member { characteristics: Characteristics { size: Some(1.0), ..Default::default() }, next_return: 9.0 });
            members
        }).collect();
        let periods: Vec<_> = months.iter().map(|m| observations(m, &[Characteristic::BookToMarket, Characteristic::Size])).collect();
        assert!(periods.iter().all(|p| p.len() == 8));
        let f = fama_macbeth(&periods).unwrap();
        assert!(close(f.coefficients[0], 0.01) && close(f.coefficients[1], 0.02) && close(f.coefficients[2], -0.001), "{:?}", f.coefficients);
    }
}

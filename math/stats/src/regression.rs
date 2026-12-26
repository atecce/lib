//! Least squares, small: X β ≈ y solved by Householder's unitary
//! triangularization (math::qr): UX = R, then R β = (Uy)₁…ₖ by back
//! substitution. X'X is never formed, so X's condition number is not
//! squared. A ridge λ is the same problem with √λ·I appended below X and
//! zeros below y. The normal equations, (X'X + λI)⁻¹X'y by Gauss-Jordan
//! elimination, stay as [`least_squares_normal`], the closed form computed,
//! for exposition and comparison.

/// A regression's result: its coefficients, in the order of `x`'s columns,
/// and each one's t-statistic (the coefficient over its standard error, from
/// the residuals' variance; with a ridge, of the ridge estimate).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub coefficients: Vec<f64>,
    pub t_stats: Vec<f64>,
}

/// `y` on `x` (each row the regressors; a constant is one of them, if
/// wanted), with ridge `lambda` (0 for ordinary least squares), by QR.
/// None with no more rows than columns, or deficient rank (a column of the
/// augmented X, to math::qr::RANK, a combination of those before it).
///
/// The t-statistics need diag (X'X + λI)⁻¹: with R the triangle of X
/// augmented by √λ·I, X'X + λI = R'R, so (X'X + λI)⁻¹ = R⁻¹R⁻ᵀ, whose
/// diagonal is the squared row norms of R⁻¹. The residual variance s² is
/// from X and y alone, dividing by n − k, as in [`least_squares_normal`].
pub fn least_squares(x: &[Vec<f64>], y: &[f64], lambda: f64) -> Option<Fit> {
    let (n, k) = (y.len(), x.first()?.len());
    if n <= k || x.len() != n { return None }
    let (qr, coefficients) = if lambda > 0.0 {
        let s = lambda.sqrt();
        let mut a = x.to_vec();
        a.extend((0..k).map(|i| (0..k).map(|j| if i == j { s } else { 0.0 }).collect()));
        let mut b = y.to_vec();
        b.extend(std::iter::repeat_n(0.0, k));
        let qr = math::qr::Qr::new(&a)?;
        let c = qr.solve(&b)?;
        (qr, c)
    } else {
        let qr = math::qr::Qr::new(x)?;
        let c = qr.solve(y)?;
        (qr, c)
    };
    let inverse_diagonal = qr.normal_inverse_diagonal()?;
    let s2 = residual_variance(x, y, &coefficients);
    let t_stats = (0..k).map(|i| coefficients[i] / (s2 * inverse_diagonal[i]).sqrt()).collect();
    Some(Fit { coefficients, t_stats })
}

/// The same regression by the normal equations, as the README derives
/// them: (X'X + λI)⁻¹ by Gauss-Jordan elimination (math::matrix::inverse),
/// times X'y. Exposition, and a comparison for [`least_squares`]: forming
/// X'X squares X's condition number, so on nearly collinear columns this
/// loses about twice the digits QR does, and can return a wrong answer with
/// no warning (math/bench: NIST's Filip). None with no more rows than
/// columns, or a singular X'X (a pivot under math::matrix::PIVOT).
pub fn least_squares_normal(x: &[Vec<f64>], y: &[f64], lambda: f64) -> Option<Fit> {
    let (n, k) = (y.len(), x.first()?.len());
    if n <= k { return None }
    // (X'X + λI)⁻¹.
    let mut xtx = vec![vec![0.0; k]; k];
    for i in 0..k {
        for j in 0..k { xtx[i][j] = x.iter().map(|r| r[i] * r[j]).sum() }
        xtx[i][i] += lambda;
    }
    let inv = math::matrix::inverse(&xtx)?;
    let xty: Vec<f64> = (0..k).map(|i| x.iter().zip(y).map(|(r, yv)| r[i] * yv).sum()).collect();
    let coefficients: Vec<f64> = (0..k).map(|i| (0..k).map(|j| inv[i][j] * xty[j]).sum()).collect();
    let s2 = residual_variance(x, y, &coefficients);
    let t_stats = (0..k).map(|i| coefficients[i] / (s2 * inv[i][i]).sqrt()).collect();
    Some(Fit { coefficients, t_stats })
}

/// s² = Σ (y_i − x_i·β)² / (n − k).
fn residual_variance(x: &[Vec<f64>], y: &[f64], coefficients: &[f64]) -> f64 {
    let residual: f64 = x.iter().zip(y).map(|(r, yv)| {
        let fit: f64 = r.iter().zip(coefficients).map(|(a, b)| a * b).sum();
        (yv - fit).powi(2)
    }).sum();
    residual / (y.len() - coefficients.len()) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_line() {
        // y = 2 + 3x, plus a little noise that cancels in pairs.
        let x: Vec<Vec<f64>> = (0..20).map(|i| vec![1.0, i as f64]).collect();
        let y: Vec<f64> = (0..20).map(|i| 2.0 + 3.0 * i as f64 + if i % 2 == 0 { 0.1 } else { -0.1 }).collect();
        for solve in [least_squares, least_squares_normal] {
            let f = solve(&x, &y, 0.0).unwrap();
            assert!((f.coefficients[0] - 2.0).abs() < 0.05 && (f.coefficients[1] - 3.0).abs() < 0.01);
            assert!(f.t_stats[1] > 100.0);
            // A ridge pulls the coefficients toward zero.
            let r = solve(&x, &y, 1000.0).unwrap();
            assert!(r.coefficients[1].abs() < f.coefficients[1].abs() + 1e-9);
            assert!(solve(&x[..1], &y[..1], 0.0).is_none());
        }
    }

    #[test]
    fn qr_and_normal_equations_agree_when_well_conditioned() {
        // Three regressors and a constant on 40 rows, with and without a
        // ridge: coefficients and t-statistics agree to rounding.
        let x: Vec<Vec<f64>> = (0..40).map(|i| {
            let t = i as f64 / 8.0;
            vec![1.0, t, ((i * 7) % 11) as f64 / 4.0, ((i * 5) % 13) as f64 - 6.0]
        }).collect();
        let y: Vec<f64> = x.iter().enumerate().map(|(i, r)| 0.5 + 2.0 * r[1] - r[2] + 0.25 * r[3] + ((i % 3) as f64 - 1.0) / 8.0).collect();
        for lambda in [0.0, 1e-6, 2.5] {
            let (q, ne) = (least_squares(&x, &y, lambda).unwrap(), least_squares_normal(&x, &y, lambda).unwrap());
            for j in 0..4 {
                assert!((q.coefficients[j] - ne.coefficients[j]).abs() < 1e-12 * (1.0 + ne.coefficients[j].abs()), "{lambda} {j}");
                assert!((q.t_stats[j] - ne.t_stats[j]).abs() < 1e-10 * (1.0 + ne.t_stats[j].abs()), "{lambda} {j}");
            }
        }
    }

    #[test]
    fn refuses_collinear_columns() {
        // The third column twice the second: no unique answer.
        let x: Vec<Vec<f64>> = (0..10).map(|i| vec![1.0, i as f64, 2.0 * i as f64]).collect();
        let y: Vec<f64> = (0..10).map(|i| i as f64).collect();
        assert!(least_squares(&x, &y, 0.0).is_none());
        // A ridge makes it unique again.
        assert!(least_squares(&x, &y, 1e-6).is_some());
    }
}

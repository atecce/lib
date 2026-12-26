//! Least squares, small: the normal equations, X'X (plus a ridge λI where
//! asked) inverted (math::matrix::inverse: Gauss-Jordan elimination with
//! partial pivoting). The
//! regressions here have a few dozen columns and a few hundred to a few
//! thousand rows: factor regressions, the fitted valuation models.

/// A regression's result: its coefficients, in the order of `x`'s columns,
/// and each one's t-statistic (the coefficient over its standard error, from
/// the residuals' variance; with a ridge, of the ridge estimate).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub coefficients: Vec<f64>,
    pub t_stats: Vec<f64>,
}

/// `y` on `x` (each row the regressors; a constant is one of them, if
/// wanted), with ridge `lambda` (0 for ordinary least squares). None with no
/// more rows than columns, or a singular X'X.
pub fn least_squares(x: &[Vec<f64>], y: &[f64], lambda: f64) -> Option<Fit> {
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
    let residual: f64 = x.iter().zip(y).map(|(r, yv)| {
        let fit: f64 = r.iter().zip(&coefficients).map(|(a, b)| a * b).sum();
        (yv - fit).powi(2)
    }).sum();
    let s2 = residual / (n - k) as f64;
    let t_stats = (0..k).map(|i| coefficients[i] / (s2 * inv[i][i]).sqrt()).collect();
    Some(Fit { coefficients, t_stats })
}

/// Pearson's correlation of paired values: the least-squares slope of one
/// on the other, each standardized. None with fewer than three pairs, or
/// where either side doesn't vary.
pub fn correlation(x: &[f64], y: &[f64]) -> Option<f64> {
    let n = x.len().min(y.len());
    if n < 3 { return None }
    let (mx, my) = (x[..n].iter().sum::<f64>() / n as f64, y[..n].iter().sum::<f64>() / n as f64);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x[..n].iter().zip(&y[..n]) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx).powi(2);
        syy += (b - my).powi(2);
    }
    if sxx == 0.0 || syy == 0.0 { return None }
    Some(sxy / (sxx * syy).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_line() {
        // y = 2 + 3x, plus a little noise that cancels in pairs.
        let x: Vec<Vec<f64>> = (0..20).map(|i| vec![1.0, i as f64]).collect();
        let y: Vec<f64> = (0..20).map(|i| 2.0 + 3.0 * i as f64 + if i % 2 == 0 { 0.1 } else { -0.1 }).collect();
        let f = least_squares(&x, &y, 0.0).unwrap();
        assert!((f.coefficients[0] - 2.0).abs() < 0.05 && (f.coefficients[1] - 3.0).abs() < 0.01);
        assert!(f.t_stats[1] > 100.0);
        // A ridge pulls the coefficients toward zero.
        let r = least_squares(&x, &y, 1000.0).unwrap();
        assert!(r.coefficients[1].abs() < f.coefficients[1].abs() + 1e-9);
        assert!(least_squares(&x[..1], &y[..1], 0.0).is_none());
    }

    #[test]
    fn correlation_of_lines() {
        let x = [1.0, 2.0, 3.0, 4.0];
        assert!((correlation(&x, &[3.0, 5.0, 7.0, 9.0]).unwrap() - 1.0).abs() < 1e-12);
        assert!((correlation(&x, &[4.0, 3.0, 2.0, 1.0]).unwrap() + 1.0).abs() < 1e-12);
        assert!(correlation(&x, &[1.0, 1.0, 1.0, 1.0]).is_none());
        assert!(correlation(&x[..2], &x[..2]).is_none());
    }
}

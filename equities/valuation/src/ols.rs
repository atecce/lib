//! Ordinary least squares, small: the normal equations solved by Gaussian
//! elimination with partial pivoting. The regressions here have a few dozen
//! columns (industries and fundamentals) and a few hundred rows.

/// β minimizing |y − Xβ|² + λ|β|², rows of `x` the observations; a small λ
/// keeps a column that one fold lacks (an industry) from making the system
/// singular. None if it is anyway.
pub fn fit(x: &[Vec<f64>], y: &[f64], lambda: f64) -> Option<Vec<f64>> {
    let k = x.first()?.len();
    let mut a = vec![vec![0.0; k + 1]; k];
    for (row, &yi) in x.iter().zip(y) {
        for i in 0..k {
            for j in 0..k {
                a[i][j] += row[i] * row[j];
            }
            a[i][k] += row[i] * yi;
        }
    }
    for (i, r) in a.iter_mut().enumerate() {
        r[i] += lambda;
    }
    solve(a)
}

/// Solves the augmented system `a` (k rows of k coefficients and the right
/// hand side).
fn solve(mut a: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let k = a.len();
    for col in 0..k {
        let pivot = (col..k).max_by(|&i, &j| a[i][col].abs().partial_cmp(&a[j][col].abs()).unwrap())?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        for row in 0..k {
            if row != col {
                let f = a[row][col] / a[col][col];
                if f != 0.0 {
                    for c in col..=k {
                        a[row][c] -= f * a[col][c];
                    }
                }
            }
        }
    }
    Some((0..k).map(|i| a[i][k] / a[i][i]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_line() {
        // y = 2 + 3x exactly.
        let x: Vec<Vec<f64>> = (0..10).map(|i| vec![1.0, i as f64]).collect();
        let y: Vec<f64> = (0..10).map(|i| 2.0 + 3.0 * i as f64).collect();
        let b = fit(&x, &y, 0.0).unwrap();
        assert!((b[0] - 2.0).abs() < 1e-9 && (b[1] - 3.0).abs() < 1e-9, "{:?}", b);
    }

    #[test]
    fn a_missing_column_is_kept_finite_by_the_ridge() {
        let x: Vec<Vec<f64>> = (0..5).map(|i| vec![1.0, i as f64, 0.0]).collect();
        let y: Vec<f64> = (0..5).map(|i| i as f64).collect();
        assert!(fit(&x, &y, 0.0).is_none());
        let b = fit(&x, &y, 1e-6).unwrap();
        assert!(b.iter().all(|v| v.is_finite()) && b[2].abs() < 1e-6);
    }
}

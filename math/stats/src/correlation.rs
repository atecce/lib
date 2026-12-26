//! Correlation and collinearity, small: Pearson's r between two series,
//! and the variance inflation factor of each of a set of regressors (how
//! much of its variance the others explain: 1 / (1 − R²) of it on them and
//! a constant). A VIF of 1 is a regressor the others say nothing about;
//! past 5 or 10, by the usual rules of thumb, the others nearly span it;
//! infinite, they span it exactly.

use crate::regression::least_squares;

/// Pearson's correlation of `x` and `y`, paired by position. None with
/// fewer than two pairs, unequal lengths, or a series without variance.
pub fn pearson(x: &[f64], y: &[f64]) -> Option<f64> {
    let n = x.len();
    if n < 2 || y.len() != n { return None }
    let (mx, my) = (x.iter().sum::<f64>() / n as f64, y.iter().sum::<f64>() / n as f64);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        let (dx, dy) = (a - mx, b - my);
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx <= 0.0 || syy <= 0.0 { return None }
    Some(sxy / (sxx * syy).sqrt())
}

/// What's left of a variance below which the others span a regressor
/// exactly (its VIF infinite): rounding, not information.
pub const EXACT: f64 = 1e-10;

/// Each column's variance inflation factor against the others, in the
/// order given (each column a regressor, its values by observation). None
/// with fewer than two columns, columns of unequal length, or no more
/// observations than the regression of one on the rest and a constant has
/// coefficients. Infinite where the others (and the constant) span a
/// column exactly, or a column is constant, or the others are themselves
/// collinear so that no regression on them is defined.
pub fn vif(columns: &[Vec<f64>]) -> Option<Vec<f64>> {
    let k = columns.len();
    let n = columns.first()?.len();
    if k < 2 || columns.iter().any(|c| c.len() != n) || n <= k { return None }
    Some((0..k).map(|j| {
        let y = &columns[j];
        let mean = y.iter().sum::<f64>() / n as f64;
        let total: f64 = y.iter().map(|v| (v - mean).powi(2)).sum();
        if total <= 0.0 { return f64::INFINITY }
        let x: Vec<Vec<f64>> = (0..n).map(|i| {
            std::iter::once(1.0).chain((0..k).filter(|&c| c != j).map(|c| columns[c][i])).collect()
        }).collect();
        let Some(fit) = least_squares(&x, y, 0.0) else { return f64::INFINITY };
        let residual: f64 = x.iter().zip(y).map(|(r, v)| {
            let f: f64 = r.iter().zip(&fit.coefficients).map(|(a, b)| a * b).sum();
            (v - f).powi(2)
        }).sum();
        let left = residual / total;
        if left < EXACT { f64::INFINITY } else { 1.0 / left }
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pearson_of_lines_and_constants() {
        let x = [1.0, 2.0, 3.0, 4.0];
        assert!((pearson(&x, &[2.0, 4.0, 6.0, 8.0]).unwrap() - 1.0).abs() < 1e-12);
        assert!((pearson(&x, &[8.0, 6.0, 4.0, 2.0]).unwrap() + 1.0).abs() < 1e-12);
        assert_eq!(pearson(&x, &[1.0; 4]), None);
        assert_eq!(pearson(&x[..1], &[1.0]), None);
    }

    /// Invented: c = a + 2b exactly, so each of the three is spanned by the
    /// other two; d, unrelated to them by construction, isn't.
    #[test]
    fn vif_of_an_exactly_collinear_set() {
        let a: Vec<f64> = (0..12).map(|i| i as f64).collect();
        let b: Vec<f64> = (0..12).map(|i| ((i * 7) % 5) as f64).collect();
        let c: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x + 2.0 * y).collect();
        let v = vif(&[a.clone(), b.clone(), c]).unwrap();
        assert!(v.iter().all(|x| x.is_infinite()), "{v:?}");
        // Two of them alone: finite, and equal (each one's R² on the other
        // is the same squared correlation).
        let w = vif(&[a.clone(), b.clone()]).unwrap();
        let r = pearson(&a, &b).unwrap();
        assert!(w.iter().all(|x| (x - 1.0 / (1.0 - r * r)).abs() < 1e-9), "{w:?} {r}");
        // Orthogonal regressors: VIF 1.
        let e = [1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
        let f = [1.0, 1.0, -1.0, -1.0, 0.0, 0.0];
        let u = vif(&[e.to_vec(), f.to_vec()]).unwrap();
        assert!(u.iter().all(|x| (x - 1.0).abs() < 1e-12), "{u:?}");
        // Too few observations for the regressions.
        assert_eq!(vif(&[a[..2].to_vec(), b[..2].to_vec()]), None);
    }
}

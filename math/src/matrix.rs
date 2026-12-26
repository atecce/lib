//! Dense matrices as rows: a square matrix's inverse by Gauss-Jordan
//! elimination with partial pivoting.

/// The smallest pivot taken as nonzero: below it the matrix is treated as
/// singular. Absolute, so it suits matrices whose entries are of order one
/// to a few thousand (normal equations of standardized regressors, sums of
/// a few thousand rows).
pub const PIVOT: f64 = 1e-14;

/// `m`'s inverse, `m` square (each row as long as there are rows): [m | I]
/// reduced to [I | m⁻¹], each column's largest remaining entry the pivot.
/// None when `m` is empty, not square, or singular (a pivot under
/// [`PIVOT`]).
pub fn inverse(m: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let k = m.len();
    if k == 0 || m.iter().any(|r| r.len() != k) { return None }
    let mut a: Vec<Vec<f64>> = m.iter().enumerate().map(|(i, r)| {
        let mut row = r.clone();
        row.extend((0..k).map(|j| if i == j { 1.0 } else { 0.0 }));
        row
    }).collect();
    for c in 0..k {
        let p = (c..k).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < PIVOT { return None }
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

    fn close(a: &[Vec<f64>], b: &[Vec<f64>]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(r, s)| r.iter().zip(s).all(|(x, y)| (x - y).abs() < 1e-12))
    }

    fn product(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
        a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, s)| x * s[j]).sum()).collect()).collect()
    }

    #[test]
    fn two_by_two_by_hand() {
        // [[4, 7], [2, 6]]: determinant 4·6 − 7·2 = 10, so the inverse is
        // [[6, −7], [−2, 4]] / 10.
        let m = vec![vec![4.0, 7.0], vec![2.0, 6.0]];
        assert!(close(&inverse(&m).unwrap(), &[vec![0.6, -0.7], vec![-0.2, 0.4]]));
    }

    #[test]
    fn needs_a_row_swap() {
        // A zero in the first pivot's place: the permutation is its own
        // inverse.
        let m = vec![vec![0.0, 1.0], vec![1.0, 0.0]];
        assert!(close(&inverse(&m).unwrap(), &m));
    }

    #[test]
    fn times_itself_is_the_identity() {
        let m = vec![vec![2.0, -1.0, 0.0], vec![-1.0, 2.0, -1.0], vec![0.0, -1.0, 2.0]];
        let identity: Vec<Vec<f64>> = (0..3).map(|i| (0..3).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
        let inv = inverse(&m).unwrap();
        assert!(close(&product(&m, &inv), &identity));
        assert!(close(&product(&inv, &m), &identity));
    }

    #[test]
    fn refuses_what_has_no_inverse() {
        assert!(inverse(&[vec![1.0, 2.0], vec![2.0, 4.0]]).is_none()); // rows proportional
        assert!(inverse(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).is_none()); // not square
        assert!(inverse(&[]).is_none());
    }
}

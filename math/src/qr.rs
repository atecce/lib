//! Unitary triangularization, after Alston S. Householder, "Unitary
//! Triangularization of a Nonsymmetric Matrix", Journal of the ACM 5(4)
//! (1958), 339–342: a matrix A brought to an upper triangle R by a sequence
//! of reflections I − 2uu*, each chosen by his Lemma to null one column
//! below the diagonal. The product U of the reflections is orthogonal, so
//! UA = R preserves A's condition, where forming A*A (the normal matrix)
//! squares it.
//!
//! His construction comes first, in his notation (data/householder_1958.tsv
//! quotes it, page and line): the Lemma and its equations (1)–(4) in
//! [`lemma`], his triangularization with v = e₁ in [`householder_1958`].
//! The real case only: his u* is uᵀ here.
//!
//! Then ours, keyed to his equations: [`Qr`], the same reflections with one
//! choice his Lemma leaves open, v = −sgn(a₁) e₁ instead of e₁, so that
//! α − v*a in (4) is a sum, never a difference (see [`Qr::new`]); the
//! least-squares solution R β = (Uy)₁…ₙ by back substitution, which his
//! page 3 points to ("the triangle representing the factorization of the
//! normal matrix A*A required for a least squares solution"); and
//! (A*A)⁻¹ = R⁻¹R⁻ᵀ from R alone.

/// The Lemma, p. 2: for a vector a ≠ 0 and a unit vector v, the unit
/// vector u with (I − 2uu*)a = ‖a‖ v. In his steps:
///
///   (1) α = ‖a‖ > 0, one square root;
///   (2) μ = 2u*a;
///   (3) μu = a − αv;
///   (4) μ² = 2α(α − v*a), the other square root;
///
/// and u = μ⁻¹(a − αv), the single reciprocation. "If α = v*a, then the
/// lemma is verified with u = 0": so here. None for a = 0 (his a ≠ 0), or
/// a and v of different lengths. `v` is taken as given: of unit length is
/// the caller's promise.
pub fn lemma(a: &[f64], v: &[f64]) -> Option<Vec<f64>> {
    if a.len() != v.len() { return None }
    let alpha = norm(a); // (1)
    if alpha == 0.0 { return None }
    let va: f64 = v.iter().zip(a).map(|(x, y)| x * y).sum();
    let mu2 = 2.0 * alpha * (alpha - va); // (4)
    if mu2 <= 0.0 { return Some(vec![0.0; a.len()]) }
    let inv_mu = 1.0 / mu2.sqrt();
    Some(a.iter().zip(v).map(|(x, y)| (x - alpha * y) * inv_mu).collect()) // (3)
}

/// (I − 2uu*) x, in place: x − 2(u*x)u.
pub fn reflect(u: &[f64], x: &mut [f64]) {
    let ux: f64 = u.iter().zip(x.iter()).map(|(a, b)| a * b).sum();
    let f = 2.0 * ux;
    for (xi, ui) in x.iter_mut().zip(u) { *xi -= f * ui }
}

/// His triangularization, p. 2, as printed: "let a be the first column of
/// A and take v = e₁ … One continues after suppressing the first row and
/// first column of the transformed matrix. After n − 1 steps, at most, the
/// matrix A is triangularized: U = Uₙ₋₁Uₙ₋₂ ⋯ U₁, UA = R." `a` is square,
/// as rows; the result is R, as rows, with each diagonal element
/// non-negative (‖a‖ times e₁). For a step whose column is already null
/// below and on the diagonal, the step is skipped (his a ≠ 0). None when
/// `a` is empty or not square.
///
/// With v = e₁, α − v*a in (4) is the difference of two nearly equal
/// numbers when a's first element is positive and dominates: kept here,
/// as he wrote it; [`Qr`] avoids it.
pub fn householder_1958(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    if n == 0 || a.iter().any(|r| r.len() != n) { return None }
    let mut cols = columns(a);
    for k in 0..n.saturating_sub(1) {
        let mut v = vec![0.0; n - k];
        v[0] = 1.0;
        let Some(u) = lemma(&cols[k][k..], &v) else { continue };
        for c in cols.iter_mut().skip(k) { reflect(&u, &mut c[k..]) }
    }
    Some(rows_of_triangle(&cols, n))
}

/// The smallest |r_jj| / ‖a_j‖ taken as a column independent of those
/// before it: below it, column j is (to rounding) a combination of columns
/// 0..j, and A has deficient rank. r_jj / ‖a_j‖ is the sine of the angle
/// between a_j and the span of the columns before it (r_jj is "the norm of
/// the projection of that column upon a certain subspace", p. 3), so the
/// test does not depend on the columns' scales.
pub const RANK: f64 = 1e-13;

/// A's triangularization UA = R by Householder's reflections, kept so that
/// U can be applied to other vectors (A as N rows of n columns, N ≥ n).
#[derive(Clone, Debug)]
pub struct Qr {
    /// R's rows, n × n, upper triangular.
    r: Vec<Vec<f64>>,
    /// The vectors u_k of U_k = I − 2u_k u_k*, each acting on rows k..N
    /// (empty where the step was skipped).
    us: Vec<Vec<f64>>,
    /// ‖a_j‖, each column's norm before the reflections.
    column_norms: Vec<f64>,
    rows: usize,
}

impl Qr {
    /// UA = R for `a` given as N rows of n columns, N ≥ n ≥ 1 (his p. 3:
    /// "a matrix A of n columns and N > n rows" gives "an upper triangle
    /// of non-null elements, and a trapezoid of zeros"). Step k is his
    /// Lemma on rows k..N of column k with v = −sgn(a_kk) e₁, so that v*a
    /// = −|a_kk| and (4) reads μ² = 2α(α + |a_kk|): no cancellation, and
    /// μ² ≥ 2α² > 0. R's diagonal then carries the sign −sgn(a_kk) (ours;
    /// his is always non-negative). Steps run k = 0..n, one more than his
    /// n − 1 when N > n, to null the last column's trapezoid too. None
    /// when `a` is empty, ragged, or has fewer rows than columns.
    pub fn new(a: &[Vec<f64>]) -> Option<Qr> {
        let rows = a.len();
        let n = a.first()?.len();
        if n == 0 || rows < n || a.iter().any(|r| r.len() != n) { return None }
        let mut cols = columns(a);
        let column_norms: Vec<f64> = cols.iter().map(|c| norm(c)).collect();
        let steps = if rows > n { n } else { n - 1 };
        let mut us = Vec::with_capacity(steps);
        for k in 0..steps {
            let x = &cols[k][k..];
            let mut v = vec![0.0; rows - k];
            v[0] = if x[0] > 0.0 { -1.0 } else { 1.0 };
            let u = match lemma(x, &v) {
                Some(u) => u,
                None => { us.push(Vec::new()); continue } // a null column: nothing to reflect
            };
            for c in cols.iter_mut().skip(k) { reflect(&u, &mut c[k..]) }
            us.push(u);
        }
        Some(Qr { r: rows_of_triangle(&cols, n), us, column_norms, rows })
    }

    /// R, as rows: n × n, upper triangular.
    pub fn r(&self) -> &[Vec<f64>] { &self.r }

    /// U y = Uₙ ⋯ U₁ y (Qᵀy in modern notation), for y of length N.
    pub fn apply_u(&self, y: &[f64]) -> Option<Vec<f64>> {
        if y.len() != self.rows { return None }
        let mut z = y.to_vec();
        for (k, u) in self.us.iter().enumerate() {
            if !u.is_empty() { reflect(u, &mut z[k..]) }
        }
        Some(z)
    }

    /// Whether some column is, to [`RANK`], a combination of those before
    /// it: |r_jj| ≤ RANK · ‖a_j‖ (a null column counts).
    pub fn rank_deficient(&self) -> bool {
        self.r.iter().zip(&self.column_norms).enumerate().any(|(j, (row, &cn))| row[j].abs() <= RANK * cn)
    }

    /// The least-squares solution of A β ≈ y: R β = (Uy)₁…ₙ, by back
    /// substitution. ‖Aβ − y‖ = ‖UAβ − Uy‖ since U preserves length, and
    /// UAβ − Uy is (Rβ − (Uy)₁…ₙ, −(Uy)ₙ₊₁…_N): only the first part
    /// depends on β, and it vanishes here. None for y of the wrong length,
    /// or deficient rank.
    pub fn solve(&self, y: &[f64]) -> Option<Vec<f64>> {
        if self.rank_deficient() { return None }
        let z = self.apply_u(y)?;
        back_substitute(&self.r, &z[..self.r.len()])
    }

    /// R⁻¹, upper triangular, column by column by back substitution on
    /// R x = e_j. None with deficient rank.
    pub fn r_inverse(&self) -> Option<Vec<Vec<f64>>> {
        if self.rank_deficient() { return None }
        let n = self.r.len();
        let mut inv = vec![vec![0.0; n]; n];
        for j in 0..n {
            let mut e = vec![0.0; n];
            e[j] = 1.0;
            let x = back_substitute(&self.r[..j + 1].iter().map(|r| r[..j + 1].to_vec()).collect::<Vec<_>>(), &e[..j + 1])?;
            for (i, xi) in x.into_iter().enumerate() { inv[i][j] = xi }
        }
        Some(inv)
    }

    /// The diagonal of (A*A)⁻¹ = (RᵀR)⁻¹ = R⁻¹R⁻ᵀ: entry i is the squared
    /// norm of row i of R⁻¹. A*A is never formed. None with deficient rank.
    pub fn normal_inverse_diagonal(&self) -> Option<Vec<f64>> {
        Some(self.r_inverse()?.iter().map(|row| row.iter().map(|v| v * v).sum()).collect())
    }
}

/// x with R x = b, R upper triangular (rows), from the last row up. None
/// when the sizes disagree or a diagonal element is zero.
pub fn back_substitute(r: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let n = r.len();
    if b.len() != n || r.iter().any(|row| row.len() != n) { return None }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let s: f64 = (i + 1..n).map(|j| r[i][j] * x[j]).sum();
        if r[i][i] == 0.0 { return None }
        x[i] = (b[i] - s) / r[i][i];
    }
    Some(x)
}

/// ‖a‖, Euclidean, scaled by the largest |aᵢ| so that the squares neither
/// overflow nor underflow (ours: his p. 3 scales A at the outset so that
/// ‖aᵢ‖ ≤ 1 instead).
fn norm(a: &[f64]) -> f64 {
    let m = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if m == 0.0 || !m.is_finite() { return m }
    m * a.iter().map(|x| (x / m) * (x / m)).sum::<f64>().sqrt()
}

/// Rows to columns.
fn columns(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.first().map_or(0, |r| r.len());
    (0..n).map(|j| a.iter().map(|r| r[j]).collect()).collect()
}

/// The upper n × n triangle of the reduced columns, as rows, zeros below.
fn rows_of_triangle(cols: &[Vec<f64>], n: usize) -> Vec<Vec<f64>> {
    (0..n).map(|i| (0..n).map(|j| if i <= j { cols[j][i] } else { 0.0 }).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// His figures, as transcribed in data/householder_1958.tsv.
    fn his(figure: &str) -> String {
        let t = include_str!("../data/householder_1958.tsv");
        let line = t.lines().filter(|l| !l.starts_with('#')).find(|l| l.split('\t').next() == Some(figure))
            .unwrap_or_else(|| panic!("{figure} not in householder_1958.tsv"));
        line.split('\t').nth(1).unwrap().to_string()
    }

    fn product(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
        a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, s)| x * s[j]).sum()).collect()).collect()
    }

    fn transpose(a: &[Vec<f64>]) -> Vec<Vec<f64>> { columns(a) }

    fn max_diff(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
        a.iter().zip(b).flat_map(|(r, s)| r.iter().zip(s).map(|(x, y)| (x - y).abs())).fold(0.0, f64::max)
    }

    fn det_upper(r: &[Vec<f64>]) -> f64 { (0..r.len()).map(|i| r[i][i]).product() }

    /// A nonsymmetric 4 × 4, exact in binary, with determinant 84 (by
    /// elimination, by hand: 2 · det [[3½, 2, −2½], [1, 4, 1], [−1, 1, 5]]
    /// = 2 · 42).
    fn four() -> Vec<Vec<f64>> {
        vec![vec![2.0, -1.0, 0.0, 3.0], vec![1.0, 3.0, 2.0, -1.0], vec![0.0, 1.0, 4.0, 1.0], vec![-2.0, 0.0, 1.0, 2.0]]
    }

    #[test]
    fn the_lemma_as_printed() {
        // (I − 2uu*)a = ‖a‖ v, u a unit vector, for v = e₁ and for an
        // oblique unit v.
        assert_eq!(his("lemma"), "(I − 2uu*)a = ‖a‖ v");
        let a = [3.0, 4.0, 12.0]; // ‖a‖ = 13
        for v in [vec![1.0, 0.0, 0.0], vec![0.0, 0.6, 0.8], vec![-1.0, 0.0, 0.0]] {
            let u = lemma(&a, &v).unwrap();
            assert!((norm(&u) - 1.0).abs() < 1e-15);
            let mut x = a.to_vec();
            reflect(&u, &mut x);
            for (xi, vi) in x.iter().zip(&v) { assert!((xi - 13.0 * vi).abs() < 1e-13, "{x:?}") }
            // (2) μ = 2u*a and (4) μ² = 2α(α − v*a) agree.
            let mu = 2.0 * u.iter().zip(&a).map(|(p, q)| p * q).sum::<f64>();
            let va: f64 = v.iter().zip(&a).map(|(p, q)| p * q).sum();
            assert!((mu * mu - 2.0 * 13.0 * (13.0 - va)).abs() < 1e-11);
        }
        // "If α = v*a, then the lemma is verified with u = 0."
        assert_eq!(lemma(&[5.0, 0.0], &[1.0, 0.0]).unwrap(), vec![0.0, 0.0]);
        assert!(lemma(&[0.0, 0.0], &[1.0, 0.0]).is_none());
    }

    #[test]
    fn det_of_a_reflection_is_minus_one() {
        // "det (I − 2uu*) = −1": for 2 × 2, with u = (cos θ, sin θ),
        // I − 2uu* = [[−cos 2θ, −sin 2θ], [−sin 2θ, cos 2θ]].
        assert_eq!(his("det-reflection"), "-1");
        let u = [0.6f64, 0.8];
        let m = [[1.0 - 2.0 * u[0] * u[0], -2.0 * u[0] * u[1]], [-2.0 * u[1] * u[0], 1.0 - 2.0 * u[1] * u[1]]];
        assert!((m[0][0] * m[1][1] - m[0][1] * m[1][0] + 1.0).abs() < 1e-15);
    }

    #[test]
    fn his_triangularization() {
        // UA = R, R upper, AᵀA = RᵀR (p. 1), det A = (−1)^(n−1) det R
        // (p. 2) when all n − 1 reflections are taken, and Hadamard's
        // |det A| ≤ Π ‖a_i‖ (p. 3).
        let a = four();
        let r = householder_1958(&a).unwrap();
        for i in 0..4 { for j in 0..i { assert_eq!(r[i][j], 0.0) } }
        for i in 0..3 { assert!(r[i][i] > 0.0) }
        assert!(max_diff(&product(&transpose(&a), &a), &product(&transpose(&r), &r)) < 1e-12);
        assert!((det_upper(&r) * (-1.0f64).powi(3) - 84.0).abs() < 1e-11, "{}", det_upper(&r));
        let hadamard: f64 = columns(&a).iter().map(|c| norm(c)).product();
        assert!(84.0 <= hadamard);
    }

    #[test]
    fn his_operation_counts() {
        // p. 1: 2(n − 1) square roots instead of n(n − 1)/2, "for n > 4 …
        // a saving of (n − 4)(n − 1)/4 square roots". As printed, then
        // recomputed: the difference is (n − 4)(n − 1)/2, twice his figure
        // (his arithmetic; noted in householder_1958.tsv).
        assert_eq!(his("saving"), "(n − 4)(n − 1)/4");
        for n in 5..40u64 {
            let saving = n * (n - 1) / 2 - 2 * (n - 1);
            assert_eq!(saving, (n - 4) * (n - 1) / 2);
            assert_ne!(saving, (n - 4) * (n - 1) / 4);
        }
        // p. 3: R costs (n − 1)(2n² + 5n + 9)/3, R⁻¹ C(n + 2, 3), and R⁻¹
        // times the U_i in reverse (n − 1)(4n² + 7n + 12)/6; altogether
        // (3n³ + 4n² + 5n − 10)/2. The parts sum to the whole for every n.
        assert_eq!(his("multiplications-total"), "(3n³ + 4n² + 5n − 10)/2");
        for n in 1..60u64 {
            let six = 2 * (n - 1) * (2 * n * n + 5 * n + 9) + (n + 2) * (n + 1) * n + (n - 1) * (4 * n * n + 7 * n + 12);
            assert_eq!(six, 3 * (3 * n * n * n + 4 * n * n + 5 * n - 10));
        }
    }

    // Ours.

    #[test]
    fn ours_triangularizes_square_and_tall() {
        // Square: R matches his up to the signs of its rows (each row of R
        // is unique up to sign, AᵀA = RᵀR being Cholesky's factor).
        let a = four();
        let ours = Qr::new(&a).unwrap();
        let his = householder_1958(&a).unwrap();
        for i in 0..4 {
            let s = ours.r()[i][i].signum() * his[i][i].signum();
            for j in 0..4 { assert!((ours.r()[i][j] - s * his[i][j]).abs() < 1e-12) }
        }
        // Tall: U applied to A's columns gives R over a trapezoid of zeros.
        let tall: Vec<Vec<f64>> = (0..7).map(|i| vec![1.0, i as f64, (i * i) as f64 / 4.0]).collect();
        let q = Qr::new(&tall).unwrap();
        for j in 0..3 {
            let z = q.apply_u(&tall.iter().map(|r| r[j]).collect::<Vec<_>>()).unwrap();
            for i in 0..7 {
                let want = if i < 3 { q.r()[i][j] } else { 0.0 };
                assert!((z[i] - want).abs() < 1e-12, "{i} {j} {z:?}");
            }
        }
        assert!(Qr::new(&tall[..2]).is_none()); // fewer rows than columns
        assert!(Qr::new(&[]).is_none());
    }

    #[test]
    fn least_squares_and_the_normal_inverse() {
        // y = 1 + 2t − t²/2 exactly on 7 points: the coefficients exactly.
        let x: Vec<Vec<f64>> = (0..7).map(|i| { let t = i as f64; vec![1.0, t, t * t] }).collect();
        let y: Vec<f64> = (0..7).map(|i| { let t = i as f64; 1.0 + 2.0 * t - t * t / 2.0 }).collect();
        let q = Qr::new(&x).unwrap();
        let b = q.solve(&y).unwrap();
        for (bi, want) in b.iter().zip([1.0, 2.0, -0.5]) { assert!((bi - want).abs() < 1e-13, "{b:?}") }
        // diag (XᵀX)⁻¹ from R against the inverse of XᵀX formed.
        let xtx = product(&transpose(&x), &x);
        let inv = crate::matrix::inverse(&xtx).unwrap();
        for (i, d) in q.normal_inverse_diagonal().unwrap().iter().enumerate() { assert!((d - inv[i][i]).abs() < 1e-12 * inv[i][i]) }
    }

    #[test]
    fn refuses_deficient_rank() {
        // The third column the sum of the first two; and a null column.
        let x: Vec<Vec<f64>> = (0..6).map(|i| { let t = i as f64; vec![1.0, t, 1.0 + t] }).collect();
        let q = Qr::new(&x).unwrap();
        assert!(q.rank_deficient());
        assert!(q.solve(&[1.0; 6]).is_none() && q.r_inverse().is_none());
        let z: Vec<Vec<f64>> = (0..4).map(|i| vec![1.0, 0.0, i as f64]).collect();
        assert!(Qr::new(&z).unwrap().rank_deficient());
        // Different scales are not deficient: a column 10¹² times another's
        // size, independent of it.
        let s: Vec<Vec<f64>> = (0..5).map(|i| vec![1.0, 1e12 * (i as f64).powi(2)]).collect();
        assert!(!Qr::new(&s).unwrap().rank_deficient());
    }
}

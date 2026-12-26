//! math, stats and series beside standard third-party crates: the same
//! problems in both, so that tests/accuracy.rs can measure each answer
//! against an exact or certified one, and examples/bench.rs can time them.
//! README.md has the inventory, the results and a recommendation for each
//! routine.
//!
//! What is here is the glue: the problems with known answers (the Hilbert
//! matrix and its exact inverse, NIST's certified least-squares data, the
//! arbitrary-precision references of ref/reference.bc), and adapters
//! from lib's rows-of-`Vec<f64>` to faer's matrices.

use faer::linalg::solvers::{DenseSolveCore, Solve, SolveLstsq};
use faer::Mat;

/// |x − exact| / |exact|, or |x − exact| where exact is 0.
pub fn rel(x: f64, exact: f64) -> f64 {
    let d = (x - exact).abs();
    if exact == 0.0 { d } else { d / exact.abs() }
}

/// The largest elementwise difference over the largest entry of `exact`:
/// a matrix's error, normwise in the max norm.
pub fn rel_matrix(x: &[Vec<f64>], exact: &[Vec<f64>]) -> f64 {
    let scale = exact.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let diff = x.iter().zip(exact).flat_map(|(r, s)| r.iter().zip(s).map(|(a, b)| (a - b).abs())).fold(0.0f64, f64::max);
    diff / scale
}

/// The same for vectors.
pub fn rel_vector(x: &[f64], exact: &[f64]) -> f64 {
    rel_matrix(&[x.to_vec()], &[exact.to_vec()])
}

/// The largest elementwise relative error, each entry against itself.
pub fn rel_each(x: &[f64], exact: &[f64]) -> f64 {
    x.iter().zip(exact).map(|(a, b)| rel(*a, *b)).fold(0.0, f64::max)
}

// Problems with known answers.

/// The Hilbert matrix of order n, H_ij = 1/(i + j + 1) from 0: the
/// classic ill-conditioned matrix (its condition number grows like
/// e^(3.5n): about 1.5e10 at n = 8, 1.7e16 at 12).
pub fn hilbert(n: usize) -> Vec<Vec<f64>> {
    (0..n).map(|i| (0..n).map(|j| 1.0 / (i + j + 1) as f64).collect()).collect()
}

fn binomial(n: u128, k: u128) -> u128 {
    if k > n { return 0 }
    let k = k.min(n - k);
    (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
}

/// The Hilbert matrix's inverse, exactly: its entries are integers,
/// (−1)^(i+j) (i + j − 1) C(n + i − 1, n − j) C(n + j − 1, n − i)
/// C(i + j − 2, i − 1)², i and j from 1 (Choi, "Tricks or Treats with the
/// Hilbert Matrix", Amer. Math. Monthly 90 (1983), 301–312). Computed in
/// u128; every entry is below 2⁵³ for n ≤ 12, so exact in f64 too.
pub fn hilbert_inverse(n: usize) -> Vec<Vec<f64>> {
    let n = n as u128;
    (1..=n).map(|i| (1..=n).map(|j| {
        let c = binomial(i + j - 2, i - 1);
        let v = (i + j - 1) * binomial(n + i - 1, n - j) * binomial(n + j - 1, n - i) * c * c;
        assert!(v < 1 << 53, "H⁻¹ of order {n} is not exact in f64");
        if (i + j) % 2 == 0 { v as f64 } else { -(v as f64) }
    }).collect()).collect()
}

/// A NIST StRD linear least-squares problem: the rows (a constant first
/// where the model has one), the response, the certified coefficients.
pub struct Certified {
    pub x: Vec<Vec<f64>>,
    pub y: Vec<f64>,
    pub coefficients: Vec<f64>,
}

fn parse_strd(text: &str, polynomial: Option<usize>) -> Certified {
    let lines: Vec<&str> = text.lines().collect();
    let coefficients: Vec<f64> = lines.iter()
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            (w.len() == 3 && w[0].starts_with('B') && w[0][1..].parse::<u32>().is_ok()).then(|| w[1].parse().unwrap())
        })
        .collect();
    // The data follow the last line beginning "Data:", the one that names
    // the columns.
    let start = lines.iter().rposition(|l| l.trim_start().starts_with("Data:")).unwrap() + 1;
    let rows: Vec<Vec<f64>> = lines[start..].iter()
        .map(|l| l.split_whitespace().map(|v| v.parse().unwrap()).collect::<Vec<f64>>())
        .filter(|r| !r.is_empty())
        .collect();
    let y = rows.iter().map(|r| r[0]).collect();
    let x = rows.iter().map(|r| match polynomial {
        Some(degree) => (0..=degree).map(|k| r[1].powi(k as i32)).collect(),
        None => std::iter::once(1.0).chain(r[1..].iter().copied()).collect(),
    }).collect();
    Certified { x, y, coefficients }
}

/// Longley (1967): 16 rows, a constant and six regressors, nearly
/// collinear. NIST: "higher level of difficulty".
pub fn longley() -> Certified { parse_strd(include_str!("../data/Longley.dat"), None) }

/// Filip (NIST): a polynomial of degree 10 in one variable over 82 rows,
/// so ill-conditioned that double precision solves it reliably by no
/// unpivoted method.
pub fn filip() -> Certified { parse_strd(include_str!("../data/Filip.dat"), Some(10)) }

/// The arbitrary-precision references, in ref/reference.bc's order.
pub fn references() -> Vec<f64> {
    include_str!("../ref/reference.out").lines().map(|l| l.trim().parse().unwrap()).collect()
}

// faer, from rows and back.

pub fn to_faer(m: &[Vec<f64>]) -> Mat<f64> {
    Mat::from_fn(m.len(), m.first().map_or(0, |r| r.len()), |i, j| m[i][j])
}

pub fn from_faer(m: &Mat<f64>) -> Vec<Vec<f64>> {
    (0..m.nrows()).map(|i| (0..m.ncols()).map(|j| m[(i, j)]).collect()).collect()
}

fn column(v: &[f64]) -> Mat<f64> { Mat::from_fn(v.len(), 1, |i, _| v[i]) }

fn first_column(m: &Mat<f64>) -> Vec<f64> { (0..m.nrows()).map(|i| m[(i, 0)]).collect() }

/// The inverse by faer's LU with partial pivoting (LAPACK's dgetrf and
/// dgetri, in Rust).
pub fn faer_inverse(m: &[Vec<f64>]) -> Vec<Vec<f64>> {
    from_faer(&to_faer(m).partial_piv_lu().inverse())
}

/// A x = b by faer's LU: the solve without forming the inverse.
pub fn faer_solve(m: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    first_column(&to_faer(m).partial_piv_lu().solve(&column(b)))
}

/// Least squares by faer's Householder QR: X never squared.
pub fn faer_least_squares(x: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    first_column(&to_faer(x).qr().solve_lstsq(&column(y)))
}

/// Least squares by faer's QR with column pivoting (LAPACK's dgeqp3).
pub fn faer_least_squares_pivoted(x: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    first_column(&to_faer(x).col_piv_qr().solve_lstsq(&column(y)))
}

/// Each column's variance inflation factor as stats::correlation::vif
/// defines it, 1/(1 − R²) on the others and a constant, each regression
/// by QR rather than the normal equations.
pub fn vif_qr(columns: &[Vec<f64>]) -> Vec<f64> {
    let (k, n) = (columns.len(), columns[0].len());
    (0..k).map(|j| {
        let y = &columns[j];
        let mean = y.iter().sum::<f64>() / n as f64;
        let total: f64 = y.iter().map(|v| (v - mean).powi(2)).sum();
        let x: Vec<Vec<f64>> = (0..n).map(|i| std::iter::once(1.0).chain((0..k).filter(|&c| c != j).map(|c| columns[c][i])).collect()).collect();
        let b = faer_least_squares(&x, y);
        let residual: f64 = x.iter().zip(y).map(|(r, v)| (v - r.iter().zip(&b).map(|(a, c)| a * c).sum::<f64>()).powi(2)).sum();
        total / residual
    }).collect()
}

/// Pearson's r from statrs' covariance and variances (one-pass,
/// Welford's updates).
pub fn statrs_pearson(x: &[f64], y: &[f64]) -> f64 {
    use statrs::statistics::Statistics;
    x.covariance(y) / (x.variance() * y.variance()).sqrt()
}

/// rand's generators and its normal distribution, re-exported for the
/// tests and the timings.
pub mod generators {
    pub use rand_distr::{Distribution, StandardNormal};
    pub use rand_xoshiro::rand_core::{Rng, SeedableRng};
    pub use rand_xoshiro::{SplitMix64, Xoshiro256PlusPlus};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hilbert_times_its_inverse() {
        let (h, g) = (hilbert(4), hilbert_inverse(4));
        // H⁻¹ of order 4: 16, −120, 240, −140 its first row.
        assert_eq!(g[0], vec![16.0, -120.0, 240.0, -140.0]);
        for i in 0..4 {
            for j in 0..4 {
                let v: f64 = (0..4).map(|k| h[i][k] * g[k][j]).sum();
                assert!((v - if i == j { 1.0 } else { 0.0 }).abs() < 1e-10);
            }
        }
        hilbert_inverse(12);
    }

    #[test]
    fn strd_files_parse() {
        let l = longley();
        assert_eq!((l.x.len(), l.x[0].len(), l.coefficients.len()), (16, 7, 7));
        let f = filip();
        assert_eq!((f.x.len(), f.x[0].len(), f.coefficients.len()), (82, 11, 11));
        assert_eq!(references().len(), 81);
    }
}

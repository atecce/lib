//! Instrumented principal components (Kelly, Pruitt and Su, "Characteristics
//! Are Covariances", Journal of Financial Economics, 2019): a factor model
//! whose loadings are each company's own, as a linear function of its
//! characteristics. Next month's return is
//!
//! ```text
//! r_{i,t+1} = z_{i,t}' Γ f_{t+1} + ε,
//! ```
//!
//! with z the company's characteristics this month (scaled to ranks in
//! [−½, ½], and a constant), Γ (L × K) shared by every company, and K
//! factors f. Γ and the factors are fitted together by alternating least
//! squares: the factors by each month's cross-section given Γ, then Γ by
//! every month given the factors. The general model with particular
//! loadings: a company's exposures follow from what it is.
//!
//! The neural version (Gu, Kelly and Xiu's autoencoder) replaces z'Γ with a
//! network; this is the linear base it extends.

use crate::simulate::Rng;

/// One month of the panel: each company's characteristics (one row each,
/// the same columns every month) and its return over the next month.
#[derive(Clone, Debug)]
pub struct Month {
    pub z: Vec<Vec<f64>>,
    pub r: Vec<f64>,
}

/// A fitted model: Γ (L rows, K columns) and the factors' realizations,
/// one K-vector a month.
#[derive(Clone, Debug)]
pub struct Fit {
    pub gamma: Vec<Vec<f64>>,
    pub factors: Vec<Vec<f64>>,
}

/// A month's raw characteristics scaled as the paper does: each column's
/// cross-sectional rank mapped to [−½, ½], missing (NaN) at 0 (the
/// median); and a constant last.
pub fn rank_scale(raw: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let (n, l) = (raw.len(), raw.first().map(|r| r.len()).unwrap_or(0));
    let mut out = vec![vec![0.0; l + 1]; n];
    for j in 0..l {
        let mut present: Vec<(f64, usize)> = (0..n).filter(|i| raw[*i][j].is_finite()).map(|i| (raw[i][j], i)).collect();
        present.sort_by(|a, b| a.0.total_cmp(&b.0));
        let m = present.len();
        for (rank, (_, i)) in present.iter().enumerate() {
            out[*i][j] = if m > 1 { rank as f64 / (m - 1) as f64 - 0.5 } else { 0.0 };
        }
    }
    for row in out.iter_mut() { row[l] = 1.0 }
    out
}

/// `a x = b`, by Gauss-Jordan elimination with partial pivoting; None when
/// singular.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-12 { return None }
        a.swap(c, p);
        b.swap(c, p);
        for r in 0..n {
            if r != c {
                let f = a[r][c] / a[c][c];
                if f != 0.0 {
                    for j in c..n { a[r][j] -= f * a[c][j] }
                    b[r] -= f * b[c];
                }
            }
        }
    }
    Some((0..n).map(|i| b[i] / a[i][i]).collect())
}

/// A symmetric matrix's eigenvalues and eigenvectors (columns), by Jacobi
/// rotations, largest first.
fn eigen(m: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = m.len();
    let mut a = m.to_vec();
    let mut v = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect::<Vec<f64>>()).collect::<Vec<_>>();
    for _ in 0..100 {
        let off: f64 = (0..n).flat_map(|i| (0..n).filter(move |j| *j != i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        if off < 1e-20 { break }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q].abs() < 1e-30 { continue }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = (if theta >= 0.0 { 1.0 } else { -1.0 }) / (theta.abs() + (theta * theta + 1.0).sqrt());
                let (c, s) = (1.0 / (t * t + 1.0).sqrt(), t / (t * t + 1.0).sqrt());
                for k in 0..n {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for k in 0..n {
                    let (vkp, vkq) = (v[k][p], v[k][q]);
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|i, j| a[*j][*j].total_cmp(&a[*i][*i]));
    let values = order.iter().map(|i| a[*i][*i]).collect();
    let vectors = (0..n).map(|r| order.iter().map(|c| v[r][*c]).collect()).collect();
    (values, vectors)
}

/// Z'Z and Z'r of a month.
fn moments(m: &Month) -> (Vec<Vec<f64>>, Vec<f64>) {
    let l = m.z.first().map(|r| r.len()).unwrap_or(0);
    let mut zz = vec![vec![0.0; l]; l];
    let mut zr = vec![0.0; l];
    for (z, r) in m.z.iter().zip(&m.r) {
        for a in 0..l {
            zr[a] += z[a] * r;
            for b in 0..l { zz[a][b] += z[a] * z[b] }
        }
    }
    (zz, zr)
}

/// The month's factors given Γ: the cross-sectional regression of its
/// returns on its companies' loadings (Z Γ).
pub fn factors_given(gamma: &[Vec<f64>], zz: &[Vec<f64>], zr: &[f64]) -> Option<Vec<f64>> {
    let (l, k) = (gamma.len(), gamma.first()?.len());
    // Γ' Z'Z Γ and Γ' Z'r.
    let zzg: Vec<Vec<f64>> = (0..l).map(|a| (0..k).map(|c| (0..l).map(|b| zz[a][b] * gamma[b][c]).sum()).collect()).collect();
    let lhs: Vec<Vec<f64>> = (0..k).map(|c| (0..k).map(|d| (0..l).map(|a| gamma[a][c] * zzg[a][d]).sum()).collect()).collect();
    let rhs: Vec<f64> = (0..k).map(|c| (0..l).map(|a| gamma[a][c] * zr[a]).sum()).collect();
    solve(lhs, rhs)
}

/// Γ and the factors with `k` factors, by alternating least squares from
/// the managed portfolios' principal components, `iterations` at most.
pub fn fit(months: &[Month], k: usize, iterations: usize) -> Option<Fit> {
    let l = months.first()?.z.first()?.len();
    let stats: Vec<(Vec<Vec<f64>>, Vec<f64>)> = months.iter().map(moments).collect();
    // Start: the leading eigenvectors of the managed portfolios' (Z'r / N)
    // second moments.
    let mut s = vec![vec![0.0; l]; l];
    for (m, (_, zr)) in months.iter().zip(&stats) {
        let n = m.r.len().max(1) as f64;
        for a in 0..l { for b in 0..l { s[a][b] += zr[a] * zr[b] / (n * n) } }
    }
    let (_, vectors) = eigen(&s);
    let mut gamma: Vec<Vec<f64>> = (0..l).map(|a| (0..k).map(|c| vectors[a][c]).collect()).collect();
    let mut factors: Vec<Vec<f64>> = Vec::new();
    for _ in 0..iterations {
        factors = stats.iter().map(|(zz, zr)| factors_given(&gamma, zz, zr)).collect::<Option<_>>()?;
        // vec(Γ) from Σ (Z'Z ⊗ f f') vec(Γ) = Σ Z'r ⊗ f, index a·K + c.
        let n = l * k;
        let mut lhs = vec![vec![0.0; n]; n];
        let mut rhs = vec![0.0; n];
        for ((zz, zr), f) in stats.iter().zip(&factors) {
            for a in 0..l {
                for c in 0..k {
                    rhs[a * k + c] += zr[a] * f[c];
                    for b in 0..l { for d in 0..k { lhs[a * k + c][b * k + d] += zz[a][b] * f[c] * f[d] } }
                }
            }
        }
        let v = solve(lhs, rhs)?;
        let next: Vec<Vec<f64>> = (0..l).map(|a| (0..k).map(|c| v[a * k + c]).collect()).collect();
        let change: f64 = next.iter().zip(&gamma).flat_map(|(x, y)| x.iter().zip(y).map(|(p, q)| (p - q).abs())).fold(0.0, f64::max);
        gamma = next;
        if change < 1e-7 { break }
    }
    factors = stats.iter().map(|(zz, zr)| factors_given(&gamma, zz, zr)).collect::<Option<_>>()?;
    Some(Fit { gamma, factors })
}

/// A company's expected return under the model: its loadings (z'Γ) times
/// the factors `f` (realized, for the fit; their mean, for a forecast).
pub fn expected(gamma: &[Vec<f64>], z: &[f64], f: &[f64]) -> f64 {
    (0..f.len()).map(|c| f[c] * (0..z.len()).map(|a| z[a] * gamma[a][c]).sum::<f64>()).sum()
}

/// A synthetic panel for tests: `l` characteristics, one factor whose
/// loading is the first characteristic plus half the second.
pub fn synthetic(months: usize, companies: usize, rng: &mut Rng) -> Vec<Month> {
    (0..months).map(|_| {
        let f = 0.01 + 0.05 * rng.normal();
        let raw: Vec<Vec<f64>> = (0..companies).map(|_| (0..3).map(|_| rng.normal()).collect()).collect();
        let z = rank_scale(&raw);
        let r = z.iter().map(|zi| (zi[0] + 0.5 * zi[1]) * f + 0.005 * rng.normal()).collect();
        Month { z, r }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_characteristic_driven_factor() {
        let mut rng = Rng::new(7);
        let months = synthetic(120, 200, &mut rng);
        let fit = fit(&months, 1, 200).unwrap();
        // Γ's direction: the first characteristic twice the second, the
        // third and the constant near zero (up to sign and scale).
        let g: Vec<f64> = fit.gamma.iter().map(|r| r[0]).collect();
        let ratio = g[1] / g[0];
        assert!((ratio - 0.5).abs() < 0.05, "{:?}", g);
        assert!(g[2].abs() < 0.05 * g[0].abs() && g[3].abs() < 0.05 * g[0].abs(), "{:?}", g);
        // Most of the returns' variation explained, month by month.
        let (mut sse, mut sst) = (0.0, 0.0);
        for (m, f) in months.iter().zip(&fit.factors) {
            for (z, r) in m.z.iter().zip(&m.r) {
                sse += (r - expected(&fit.gamma, z, f)).powi(2);
                sst += r * r;
            }
        }
        assert!(1.0 - sse / sst > 0.6, "{}", 1.0 - sse / sst);
        let (values, _) = eigen(&[vec![2.0, 1.0], vec![1.0, 2.0]]);
        assert!((values[0] - 3.0).abs() < 1e-9 && (values[1] - 1.0).abs() < 1e-9);
    }
}

//! The calculus of variations, numerically: a functional
//!
//!   S[q] = ∫ L(t, q, q̇) dt,  t from t₀ to t₁,
//!
//! of a path q: [t₀, t₁] → ℝᵈ, taken over the path discretized at n + 1
//! equally spaced nodes; its Euler–Lagrange residual
//!
//!   E(q) = ∂L/∂q − d/dt ∂L/∂q̇,
//!
//! zero along a path that makes S stationary; and Newton's method on the
//! discretized S for a stationary path between fixed endpoints.
//!
//! The discretization is the midpoint rule: on each segment, between nodes
//! q_j and q_{j+1} a step h apart, L is taken at the segment's middle,
//! t_j + h/2 and (q_j + q_{j+1})/2, with q̇ = (q_{j+1} − q_j)/h, so
//!
//!   S_h = Σ_j h L(t_j + h/2, (q_j + q_{j+1})/2, (q_{j+1} − q_j)/h).
//!
//! Its gradient with respect to an interior node, divided by h, is the
//! discrete Euler–Lagrange residual,
//!
//!   E_k = ½(L_q⁽ᵏ⁻¹⁾ + L_q⁽ᵏ⁾) − (L_q̇⁽ᵏ⁾ − L_q̇⁽ᵏ⁻¹⁾)/h,
//!
//! the superscript the segment, which tends to E(q) at t_k as h → 0
//! (error O(h²) for a smooth path). The partial derivatives of L are taken
//! by central differences; the Newton step's matrix (the Hessian of S_h,
//! block-tridiagonal, d × d blocks) by central differences of E. The
//! classical cases are the tests: the straight line (the shortest path, a
//! minimum of ∫ √(1 + y′²) dx) and the brachistochrone (∫ √((1 + y′²)/y)
//! dx, least on the cycloid; Johann Bernoulli's problem of 1696).

use crate::matrix::inverse;

/// A path in ℝᵈ sampled at n + 1 equally spaced times from `t0` to `t1`:
/// `q[k]` is the point at t₀ + k (t₁ − t₀)/n. `q[0]` and `q[n]` are the
/// endpoints, held fixed by [`stationary`].
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub t0: f64,
    pub t1: f64,
    pub q: Vec<Vec<f64>>,
}

impl Path {
    /// `f` sampled at n + 1 nodes (n ≥ 1).
    pub fn from_fn(t0: f64, t1: f64, n: usize, f: impl Fn(f64) -> Vec<f64>) -> Path {
        let h = (t1 - t0) / n as f64;
        Path { t0, t1, q: (0..=n).map(|k| f(t0 + k as f64 * h)).collect() }
    }

    /// The straight line from `a` at t₀ to `b` at t₁, uniformly traversed.
    pub fn line(t0: f64, t1: f64, a: &[f64], b: &[f64], n: usize) -> Path {
        Path::from_fn(t0, t1, n, |t| {
            let s = (t - t0) / (t1 - t0);
            a.iter().zip(b).map(|(x, y)| x + s * (y - x)).collect()
        })
    }

    /// The number of segments, n.
    pub fn segments(&self) -> usize { self.q.len() - 1 }

    /// The step between nodes, h = (t₁ − t₀)/n.
    pub fn step(&self) -> f64 { (self.t1 - self.t0) / self.segments() as f64 }

    /// The time at node k.
    pub fn time(&self, k: usize) -> f64 { self.t0 + k as f64 * self.step() }

    /// The dimension d of the space the path is in.
    pub fn dimension(&self) -> usize { self.q[0].len() }
}

/// The relative step of the five-point central differences that take L's
/// partial derivatives: about the fifth root of the machine epsilon, where
/// the truncation error (step⁴) and the rounding error (ε/step) balance,
/// both near 10⁻¹³.
pub const D: f64 = 1e-3;

/// The midpoint of segment j, its velocity and its time.
fn segment(path: &Path, j: usize) -> (f64, Vec<f64>, Vec<f64>) {
    let h = path.step();
    let (a, b) = (&path.q[j], &path.q[j + 1]);
    let m = a.iter().zip(b).map(|(x, y)| 0.5 * (x + y)).collect();
    let v = a.iter().zip(b).map(|(x, y)| (y - x) / h).collect();
    (path.t0 + (j as f64 + 0.5) * h, m, v)
}

/// ∂L/∂x_i at x, x = q or q̇ (the other held), by the five-point central
/// difference (f(x − 2d) − 8f(x − d) + 8f(x + d) − f(x + 2d))/12d. The
/// step is D max(|x_i|, 1), cut to |x_i|/4 where that would carry x_i ± 2d
/// across zero (so an integrand defined for x_i > 0 only is never asked
/// outside it).
fn partial(l: &impl Fn(f64, &[f64], &[f64]) -> f64, t: f64, q: &[f64], v: &[f64], of_v: bool) -> Vec<f64> {
    let x = if of_v { v } else { q };
    (0..x.len()).map(|i| {
        let mut d = D * x[i].abs().max(1.0);
        if x[i] != 0.0 && 2.0 * d >= x[i].abs() { d = x[i].abs() / 4.0 }
        let at = |s: f64| {
            let mut y = x.to_vec();
            y[i] += s * d;
            if of_v { l(t, q, &y) } else { l(t, &y, v) }
        };
        (at(-2.0) - 8.0 * at(-1.0) + 8.0 * at(1.0) - at(2.0)) / (12.0 * d)
    }).collect()
}

/// L_q and L_q̇ on segment j.
fn segment_partials(l: &impl Fn(f64, &[f64], &[f64]) -> f64, path: &Path, j: usize) -> (Vec<f64>, Vec<f64>) {
    let (t, m, v) = segment(path, j);
    (partial(l, t, &m, &v, false), partial(l, t, &m, &v, true))
}

/// The discretized functional S_h (the midpoint rule; see the module).
pub fn action(l: &impl Fn(f64, &[f64], &[f64]) -> f64, path: &Path) -> f64 {
    let h = path.step();
    (0..path.segments()).map(|j| {
        let (t, m, v) = segment(path, j);
        h * l(t, &m, &v)
    }).sum()
}

/// The discrete Euler–Lagrange residual at interior node k, 1 ≤ k < n:
/// (1/h) ∂S_h/∂q_k.
fn node_residual(l: &impl Fn(f64, &[f64], &[f64]) -> f64, path: &Path, k: usize) -> Vec<f64> {
    let h = path.step();
    let (q0, v0) = segment_partials(l, path, k - 1);
    let (q1, v1) = segment_partials(l, path, k);
    (0..q0.len()).map(|i| 0.5 * (q0[i] + q1[i]) - (v1[i] - v0[i]) / h).collect()
}

/// The Euler–Lagrange residual E = ∂L/∂q − d/dt ∂L/∂q̇ at each interior
/// node, k = 1 … n − 1 (the module's E_k): zero where the path makes the
/// discretized functional stationary, and within O(h²) of the continuous
/// residual along a smooth path.
pub fn euler_lagrange_residual(l: &impl Fn(f64, &[f64], &[f64]) -> f64, path: &Path) -> Vec<Vec<f64>> {
    (1..path.segments()).map(|k| node_residual(l, path, k)).collect()
}

/// The largest |E_k,i| over the interior nodes and components.
pub fn residual_norm(l: &impl Fn(f64, &[f64], &[f64]) -> f64, path: &Path) -> f64 {
    euler_lagrange_residual(l, path).iter().flatten().fold(0.0, |a, x| a.max(x.abs()))
}

/// A stationary path's search: what [`stationary`] returns.
#[derive(Clone, Debug)]
pub struct Stationary {
    pub path: Path,
    /// Newton steps taken.
    pub iterations: usize,
    /// The largest |E_k,i| at the end.
    pub residual: f64,
}

/// A path between `guess`'s fixed endpoints that makes S_h stationary:
/// Newton's method on the interior nodes, E(q + Δ) ≈ E(q) + J Δ = 0, J
/// the Jacobian of the residual (h⁻¹ times the Hessian of S_h), block-
/// tridiagonal and solved block by block. Each step is halved, up to 40
/// times, until the residual's sum of squares falls and S_h stays finite (a guard
/// for integrands defined on part of the space only, as √(…/y) for y >
/// 0). Stops when the largest |E_k,i| is under `tol` (returns it) or after
/// `max_iter` steps or a singular block (None). Stationary, not
/// necessarily least: past a conjugate point the same equations hold at a
/// saddle.
pub fn stationary(l: &impl Fn(f64, &[f64], &[f64]) -> f64, guess: Path, tol: f64, max_iter: usize) -> Option<Stationary> {
    let mut path = guess;
    let n = path.segments();
    let d = path.dimension();
    if n < 2 { return Some(Stationary { residual: 0.0, path, iterations: 0 }) }
    let max = |r: &[Vec<f64>]| r.iter().flatten().fold(0.0f64, |a, x| a.max(x.abs()));
    let squares = |r: &[Vec<f64>]| r.iter().flatten().map(|x| x * x).sum::<f64>();
    let mut r = euler_lagrange_residual(l, &path);
    let mut merit = squares(&r);
    for it in 0..max_iter {
        if max(&r) < tol { return Some(Stationary { residual: max(&r), path, iterations: it }) }
        let delta = newton_step(l, &path, &r)?;
        let mut alpha = 1.0;
        let mut accepted = false;
        for _ in 0..40 {
            let mut trial = path.clone();
            for k in 1..n {
                for i in 0..d { trial.q[k][i] -= alpha * delta[k - 1][i] }
            }
            if action(l, &trial).is_finite() {
                let rt = euler_lagrange_residual(l, &trial);
                let mt = squares(&rt);
                if mt.is_finite() && mt < merit {
                    path = trial;
                    r = rt;
                    merit = mt;
                    accepted = true;
                    break;
                }
            }
            alpha *= 0.5;
        }
        if !accepted { break }
    }
    (max(&r) < tol).then_some(Stationary { residual: max(&r), path, iterations: max_iter })
}

/// Δ solving J Δ = r for the interior nodes, J block-tridiagonal: block
/// (k, k′) is ∂E_k/∂q_{k′}, nonzero for |k − k′| ≤ 1, each by central
/// differences of E. Solved by block elimination (the Thomas algorithm
/// with d × d blocks), each pivot block inverted by `matrix::inverse`.
fn newton_step(l: &impl Fn(f64, &[f64], &[f64]) -> f64, path: &Path, r: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = path.segments();
    let d = path.dimension();
    let m = n - 1; // interior nodes 1..n, as rows 0..m
    // lower[k] = ∂E_{k}/∂q_{k−1}, diag[k] = ∂E_k/∂q_k, upper[k] = ∂E_k/∂q_{k+1}, rows by interior index.
    let zero = || vec![vec![0.0; d]; d];
    let (mut lower, mut diag, mut upper) = (vec![zero(); m], vec![zero(); m], vec![zero(); m]);
    let mut work = path.clone();
    for c in 0..m {
        let node = c + 1;
        for i in 0..d {
            let x = path.q[node][i];
            let mut e = 1e-4 * x.abs().max(1.0);
            if x != 0.0 && e >= x.abs() / 8.0 { e = x.abs() / 8.0 }
            let rows: Vec<usize> = (c.saturating_sub(1)..=(c + 1).min(m - 1)).collect();
            work.q[node][i] = x + e;
            let up: Vec<Vec<f64>> = rows.iter().map(|&k| node_residual(l, &work, k + 1)).collect();
            work.q[node][i] = x - e;
            let down: Vec<Vec<f64>> = rows.iter().map(|&k| node_residual(l, &work, k + 1)).collect();
            work.q[node][i] = x;
            for (w, &k) in rows.iter().enumerate() {
                for a in 0..d {
                    let g = (up[w][a] - down[w][a]) / (2.0 * e);
                    if k + 1 == c { upper[k][a][i] = g } else if k == c { diag[k][a][i] = g } else { lower[k][a][i] = g }
                }
            }
        }
    }
    // Forward elimination: diag′_k = diag_k − lower_k diag′_{k−1}⁻¹ upper_{k−1}, r′ likewise.
    let mul = |a: &[Vec<f64>], b: &[Vec<f64>]| -> Vec<Vec<f64>> {
        (0..d).map(|i| (0..d).map(|j| (0..d).map(|k| a[i][k] * b[k][j]).sum()).collect()).collect()
    };
    let apply = |a: &[Vec<f64>], x: &[f64]| -> Vec<f64> { (0..d).map(|i| (0..d).map(|k| a[i][k] * x[k]).sum()).collect() };
    let mut inv: Vec<Vec<Vec<f64>>> = Vec::with_capacity(m);
    let mut rr = r.to_vec();
    for k in 0..m {
        if k > 0 {
            let f = mul(&lower[k], &inv[k - 1]);
            let fu = mul(&f, &upper[k - 1]);
            let fr = apply(&f, &rr[k - 1]);
            for a in 0..d {
                for b in 0..d { diag[k][a][b] -= fu[a][b] }
                rr[k][a] -= fr[a];
            }
        }
        inv.push(inverse(&diag[k])?);
    }
    // Back substitution.
    let mut x = vec![vec![0.0; d]; m];
    for k in (0..m).rev() {
        let mut rhs = rr[k].clone();
        if k + 1 < m {
            let u = apply(&upper[k], &x[k + 1]);
            for a in 0..d { rhs[a] -= u[a] }
        }
        x[k] = apply(&inv[k], &rhs);
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arc length of a graph y(x): ∫ √(1 + y′²) dx.
    fn length(_: f64, _: &[f64], v: &[f64]) -> f64 { (1.0 + v[0] * v[0]).sqrt() }

    /// The shortest path between two points is the straight line: from a
    /// bent guess, Newton finds the line (to 10⁻⁹ at every node), its
    /// functional the distance, and the straight line's residual is zero
    /// to start with.
    #[test]
    fn the_straight_line_is_shortest() {
        let (a, b) = (1.0, 3.0);
        let bent = Path::from_fn(0.0, 2.0, 40, |x| vec![a + (b - a) * x / 2.0 + (std::f64::consts::PI * x / 2.0).sin()]);
        assert!(residual_norm(&length, &bent) > 0.1);
        let s = stationary(&length, bent, 1e-10, 30).expect("converges");
        assert!(s.iterations <= 10, "{} steps", s.iterations);
        for (k, q) in s.path.q.iter().enumerate() {
            let x = s.path.time(k);
            assert!((q[0] - (a + (b - a) * x / 2.0)).abs() < 1e-9, "node {k}: {}", q[0]);
        }
        let distance = (4.0f64 + 4.0).sqrt();
        assert!((action(&length, &s.path) - distance).abs() < 1e-12);
        let line = Path::line(0.0, 2.0, &[a], &[b], 40);
        assert!(residual_norm(&length, &line) < 1e-9);
    }

    /// In two dimensions, ∫ ½|q̇|² dt is stationary on the straight line
    /// traversed at constant speed; the Newton step is exact for a
    /// quadratic functional, so one step from any guess.
    #[test]
    fn a_quadratic_functional_in_the_plane() {
        let l = |_: f64, _: &[f64], v: &[f64]| 0.5 * (v[0] * v[0] + v[1] * v[1]);
        let guess = Path::from_fn(0.0, 1.0, 30, |t| vec![t * t, (3.0 * t).sin()]);
        let end = guess.q[30].clone();
        let s = stationary(&l, guess, 1e-8, 5).unwrap();
        assert!(s.iterations <= 2);
        let line = Path::line(0.0, 1.0, &[0.0, 0.0], &end, 30);
        for (p, q) in s.path.q.iter().zip(&line.q) {
            assert!((p[0] - q[0]).abs() < 1e-7 && (p[1] - q[1]).abs() < 1e-7);
        }
    }

    /// The brachistochrone: ∫ √((1 + y′²)/y) dx, y measured downward from
    /// the start, is least on the cycloid x = a(θ − sin θ), y = a(1 −
    /// cos θ) through both ends, and along it the functional is √(2a) θ₁
    /// (ds/√y = √(2a) dθ). The cycloid leaves the start vertically, and a
    /// graph y(x) on equal steps of x handles that cusp badly (the first
    /// segment's midpoint undercounts a steep drop), so the same functional
    /// is taken in the variable s = √y with x the path: y = s², dy = 2s ds,
    /// and it becomes ∫ √(4 + ẋ²/s²) ds, smooth up to s = 0 (x ∝ s³
    /// there). With the end at θ₁ = π/2 (a = 1: s₁ = 1, x₁ = π/2 − 1),
    /// Newton finds the cycloid: the discretized minimum approaches √2 π/2
    /// as h² (relative errors 1.66 × 10⁻⁵ at 40 segments, 4.14 × 10⁻⁶ at
    /// 80), below the chord's, and its nodes lie on the cycloid to 10⁻³.
    #[test]
    fn the_brachistochrone_is_the_cycloid() {
        let l = |s: f64, _: &[f64], v: &[f64]| (4.0 + v[0] * v[0] / (s * s)).sqrt();
        let theta1 = std::f64::consts::FRAC_PI_2;
        let x1 = theta1 - theta1.sin();
        let exact = 2f64.sqrt() * theta1;
        // x on the cycloid at s: y = s² = 1 − cos θ.
        let cycloid = |s: f64| { let th = (1.0 - s * s).acos(); th - th.sin() };
        let mut errors = Vec::new();
        for n in [40, 80] {
            let chord = Path::line(0.0, 1.0, &[0.0], &[x1], n);
            let straight = action(&l, &chord);
            // Started from x₁s³, the cusp's own order: from the chord, whose
            // first segment is steep where ẋ/s saturates the integrand's
            // slope, Newton's model is poor and the halvings slow.
            let cubic = Path::from_fn(0.0, 1.0, n, |s| vec![x1 * s * s * s]);
            let s = stationary(&l, cubic, 1e-9, 60).expect("converges");
            let v = action(&l, &s.path);
            assert!(v < straight, "the cycloid beats the chord: {v} against {straight}");
            errors.push((v - exact) / exact);
            for (k, q) in s.path.q.iter().enumerate() {
                let sk = s.path.time(k);
                assert!((q[0] - cycloid(sk)).abs() < 1e-3, "n {n}, s {sk}: {} against {}", q[0], cycloid(sk));
            }
        }
        eprintln!("brachistochrone: relative errors {errors:?}");
        assert!(errors[1].abs() < 1e-4, "{errors:?}");
        assert!((errors[0] / errors[1] - 4.0).abs() < 0.3, "{errors:?}");
        // The exact cycloid, sampled, leaves a residual of order h² (away
        // from s = 0, where the integrand's scale grows as 1/s).
        let far = |n: usize| {
            let on = Path::from_fn(0.0, 1.0, n, |s| vec![cycloid(s)]);
            euler_lagrange_residual(&l, &on).iter().skip(n / 4).fold(0.0f64, |a, e| a.max(e[0].abs()))
        };
        let (r80, r160) = (far(80), far(160));
        eprintln!("brachistochrone: the cycloid's residual {r80:e}, {r160:e}");
        assert!(r160 < 1e-3 && (r80 / r160 - 4.0).abs() < 0.4, "{r80} {r160}");
    }
}

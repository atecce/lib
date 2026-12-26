//! Ordinary differential equations, numerically: the integral curves of a
//! vector field (its streamlines), by Runge–Kutta of the fourth order; a
//! step of the same for any system y′ = f(t, y) (`rk4_step`); and for a
//! separable Hamiltonian system, H(q, p) = T(p) + V(q), the
//! Störmer–Verlet step (`verlet_step`, leapfrog), symplectic and of the
//! second order.
//!
//! The two answer different questions. RK4 is the more accurate over a
//! short time (global error O(h⁴) against O(h²)), but it is not
//! symplectic: on a conservative system its error in H grows steadily, in
//! proportion to the time. Verlet preserves the symplectic form, so it
//! exactly conserves a nearby Hamiltonian H + O(h²), and its error in H
//! stays bounded over any number of steps. The tests' `ours` module shows
//! both on a long oscillation and a long eccentric orbit. The scheme is
//! Störmer's, brought into molecular simulation by L. Verlet, "Computer
//! 'Experiments' on Classical Fluids. I. Thermodynamical Properties of
//! Lennard-Jones Molecules", Physical Review 159 (1967) 98–103 (cited, not
//! transcribed: no canon is drawn from it here).

use crate::{calculus::VectorField, vector::Vec3};

/// One step of the classical Runge–Kutta method of the fourth order for
/// y′ = f(t, y), from y at t to t + h.
pub fn rk4_step(f: &impl Fn(f64, &[f64]) -> Vec<f64>, t: f64, y: &[f64], h: f64) -> Vec<f64> {
    let add = |a: &[f64], b: &[f64], s: f64| -> Vec<f64> { a.iter().zip(b).map(|(x, y)| x + s * y).collect() };
    let k1 = f(t, y);
    let k2 = f(t + h / 2.0, &add(y, &k1, h / 2.0));
    let k3 = f(t + h / 2.0, &add(y, &k2, h / 2.0));
    let k4 = f(t + h, &add(y, &k3, h));
    (0..y.len()).map(|i| y[i] + h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])).collect()
}

/// Hamilton's equations of a separable system, dq/dt = ∂T/∂p, dp/dt =
/// −∂V/∂q, as a first-order system in y = (q, p) (q's d components, then
/// p's), for [`rk4_step`]. `dt_dp` is ∂T/∂p, `dv_dq` ∂V/∂q.
pub fn hamiltonian_field<'a>(
    dt_dp: &'a impl Fn(&[f64]) -> Vec<f64>,
    dv_dq: &'a impl Fn(&[f64]) -> Vec<f64>,
) -> impl Fn(f64, &[f64]) -> Vec<f64> + 'a {
    move |_, y| {
        let d = y.len() / 2;
        let (q, p) = y.split_at(d);
        let mut out = dt_dp(p);
        out.extend(dv_dq(q).into_iter().map(|g| -g));
        out
    }
}

/// One Störmer–Verlet step (kick, drift, kick) of a separable Hamiltonian
/// system H(q, p) = T(p) + V(q), from (q, p) to time h later:
///
///   p½ = p − (h/2) ∂V/∂q(q),  q′ = q + h ∂T/∂p(p½),  p′ = p½ − (h/2) ∂V/∂q(q′).
///
/// Symplectic, symmetric (h → −h retraces it), of the second order.
pub fn verlet_step(
    dt_dp: &impl Fn(&[f64]) -> Vec<f64>,
    dv_dq: &impl Fn(&[f64]) -> Vec<f64>,
    q: &mut [f64],
    p: &mut [f64],
    h: f64,
) {
    for (pi, g) in p.iter_mut().zip(dv_dq(q)) { *pi -= h / 2.0 * g }
    for (qi, v) in q.iter_mut().zip(dt_dp(p)) { *qi += h * v }
    for (pi, g) in p.iter_mut().zip(dv_dq(q)) { *pi -= h / 2.0 * g }
}

/// A streamline from `seed`: the curve everywhere tangent to the field,
/// dr/ds = F(r) / |F(r)|, stepped `step` at a time in arc length (the
/// field normalised, so the step is a length whatever the field's
/// strength), at most `steps` steps, stopping where the field vanishes or
/// leaves `bounds`. Negative `step` traces it backwards.
pub fn streamline(f: &impl VectorField, seed: Vec3, step: f64, steps: usize, bounds: Option<(Vec3, Vec3)>) -> Vec<Vec3> {
    let dir = |p: Vec3| f.at(p).unit();
    let inside = |p: Vec3| bounds.map_or(true, |(lo, hi)| (0..3).all(|i| p.get(i) >= lo.get(i) && p.get(i) <= hi.get(i)));
    let mut out = vec![seed];
    let mut p = seed;
    for _ in 0..steps {
        let k1 = dir(p);
        if k1 == Vec3::ZERO { break }
        let k2 = dir(p + k1 * (step / 2.0));
        let k3 = dir(p + k2 * (step / 2.0));
        let k4 = dir(p + k3 * step);
        p += (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (step / 6.0);
        if !inside(p) || !p.x.is_finite() { break }
        out.push(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A circulating field's streamline closes on itself: after 2π of arc
    /// at radius 1 it's back where it began.
    #[test]
    fn streamline_closes_around_a_vortex() {
        let f = |p: Vec3| Vec3::new(-p.y, p.x, 0.0);
        let n = 1000;
        let line = streamline(&f, Vec3::X, 2.0 * std::f64::consts::PI / n as f64, n, None);
        assert_eq!(line.len(), n + 1);
        assert!(line.last().unwrap().distance(Vec3::X) < 1e-6);
        assert!(line.iter().all(|p| (p.norm() - 1.0).abs() < 1e-6));
        let bounded = streamline(&f, Vec3::X, 0.01, 1000, Some((Vec3::new(0.0, -1.0, -1.0), Vec3::new(2.0, 2.0, 1.0))));
        assert!(bounded.len() < 1000, "it stops leaving x ≥ 0");
    }
}

/// Ours: RK4 against Störmer–Verlet on two separable Hamiltonian systems,
/// H = p²/2 + q²/2 (the harmonic oscillation, period 2π) and H = |p|²/2 −
/// 1/|q| in the plane (Kepler's problem; an ellipse of eccentricity ½,
/// semi-major axis 1, period 2π, H = −½). The orders, then the long run.
#[cfg(test)]
mod ours {
    use super::*;
    use std::f64::consts::TAU;

    fn ident(p: &[f64]) -> Vec<f64> { p.to_vec() }
    fn quadratic(q: &[f64]) -> Vec<f64> { q.to_vec() }
    fn inverse_distance(q: &[f64]) -> Vec<f64> {
        let r3 = (q[0] * q[0] + q[1] * q[1]).powf(1.5);
        vec![q[0] / r3, q[1] / r3]
    }
    fn oscillation_h(q: &[f64], p: &[f64]) -> f64 { 0.5 * (p[0] * p[0] + q[0] * q[0]) }
    fn kepler_h(q: &[f64], p: &[f64]) -> f64 { 0.5 * (p[0] * p[0] + p[1] * p[1]) - 1.0 / q[0].hypot(q[1]) }
    /// The ellipse e = ½, a = 1, at its point nearest the centre: q = (1 − e, 0), p = (0, √((1 + e)/(1 − e))).
    fn kepler_start() -> (Vec<f64>, Vec<f64>) { (vec![0.5, 0.0], vec![0.0, 3f64.sqrt()]) }

    /// The error at t = 1 of each method on the oscillation (exact q = cos
    /// t from q = 1, p = 0), at h = 0.1 and 0.05: halving h divides RK4's
    /// error by 2⁴ = 16 and Verlet's by 2² = 4 (within 5 %).
    #[test]
    fn orders_four_and_two() {
        let f = hamiltonian_field(&ident, &quadratic);
        let error = |h: f64, verlet: bool| {
            let n = (1.0 / h).round() as usize;
            let (mut q, mut p) = (vec![1.0], vec![0.0]);
            for i in 0..n {
                if verlet { verlet_step(&ident, &quadratic, &mut q, &mut p, h) } else {
                    let y = rk4_step(&f, i as f64 * h, &[q[0], p[0]], h);
                    (q[0], p[0]) = (y[0], y[1]);
                }
            }
            (q[0] - 1f64.cos()).hypot(p[0] + 1f64.sin())
        };
        let rk = error(0.1, false) / error(0.05, false);
        let sv = error(0.1, true) / error(0.05, true);
        eprintln!("orders: RK4 ratio {rk}, Verlet ratio {sv}");
        assert!((rk / 16.0 - 1.0).abs() < 0.05, "RK4 ratio {rk}");
        assert!((sv / 4.0 - 1.0).abs() < 0.05, "Verlet ratio {sv}");
    }

    /// The largest |ΔH|/|H₀| over a run, and the last ΔH/|H₀|.
    fn run(h: f64, steps: usize, q0: &[f64], p0: &[f64], dv: &impl Fn(&[f64]) -> Vec<f64>, hamiltonian: &impl Fn(&[f64], &[f64]) -> f64, verlet: bool) -> (f64, f64) {
        let f = hamiltonian_field(&ident, dv);
        let d = q0.len();
        let e0 = hamiltonian(q0, p0);
        let (mut q, mut p) = (q0.to_vec(), p0.to_vec());
        let mut worst: f64 = 0.0;
        let mut last = 0.0;
        for i in 0..steps {
            if verlet { verlet_step(&ident, dv, &mut q, &mut p, h) } else {
                let mut y = q.clone();
                y.extend(&p);
                let y = rk4_step(&f, i as f64 * h, &y, h);
                q.copy_from_slice(&y[..d]);
                p.copy_from_slice(&y[d..]);
            }
            last = (hamiltonian(&q, &p) - e0) / e0.abs();
            worst = worst.max(last.abs());
        }
        (worst, last)
    }

    /// The oscillation at h = 0.2 (about 31 steps a period): over 3 200
    /// periods RK4's H falls steadily (its amplification per step is
    /// 1 − h⁶/144 + …, so ΔH/H ≈ −h⁶/72 a step: −8.9 × 10⁻⁷, −0.085 after
    /// 10⁵ steps, the decay compounding), ten times as much after ten
    /// times the steps; Verlet's error stays under h²/4 = 0.01, the same
    /// over 10⁴ steps as over 10⁵.
    #[test]
    fn oscillation_drift_against_bounded() {
        let h = 0.2;
        let (_, rk_short) = run(h, 10_000, &[1.0], &[0.0], &quadratic, &oscillation_h, false);
        let (_, rk_long) = run(h, 100_000, &[1.0], &[0.0], &quadratic, &oscillation_h, false);
        let (sv_short, _) = run(h, 10_000, &[1.0], &[0.0], &quadratic, &oscillation_h, true);
        let (sv_long, _) = run(h, 100_000, &[1.0], &[0.0], &quadratic, &oscillation_h, true);
        eprintln!("oscillation: RK4 ΔH/H {rk_short:e} → {rk_long:e}; Verlet max {sv_short:e} → {sv_long:e}");
        let compounded = (1.0 - h.powi(6) / 72.0f64).powi(100_000) - 1.0;
        assert!((rk_long / compounded - 1.0).abs() < 0.05, "RK4 after 10⁵ steps: {rk_long} against {compounded}");
        assert!((rk_long / rk_short - 10.0).abs() < 0.7, "RK4 {rk_short} then {rk_long}");
        assert!(sv_long < h * h / 4.0, "Verlet {sv_long}");
        assert!((sv_long / sv_short - 1.0).abs() < 0.01, "Verlet {sv_short} then {sv_long}");
        assert!(rk_long.abs() > 8.0 * sv_long);
    }

    /// The ellipse e = ½ at h = TAU/100 (100 steps an orbit), 1 000 orbits:
    /// RK4's error in H grows in proportion to the time (ten times the
    /// steps, ten times the error); Verlet's stays within a bound set in
    /// the first orbits, and ends below RK4's.
    #[test]
    fn kepler_drift_against_bounded() {
        let h = TAU / 100.0;
        let (q0, p0) = kepler_start();
        assert!((kepler_h(&q0, &p0) + 0.5).abs() < 1e-15);
        let (_, rk_short) = run(h, 10_000, &q0, &p0, &inverse_distance, &kepler_h, false);
        let (_, rk_long) = run(h, 100_000, &q0, &p0, &inverse_distance, &kepler_h, false);
        let (sv_short, _) = run(h, 10_000, &q0, &p0, &inverse_distance, &kepler_h, true);
        let (sv_long, _) = run(h, 100_000, &q0, &p0, &inverse_distance, &kepler_h, true);
        eprintln!("kepler: RK4 ΔH/H {rk_short:e} → {rk_long:e}; Verlet max {sv_short:e} → {sv_long:e}");
        assert!((rk_long / rk_short - 10.0).abs() < 1.0, "RK4 {rk_short} then {rk_long}");
        assert!(sv_long < 1.01 * sv_short, "Verlet {sv_short} then {sv_long}");
        // RK4 is the better over 100 orbits, Verlet over 1 000.
        assert!(rk_short.abs() < sv_short / 3.0, "RK4 {rk_short}, Verlet {sv_short}");
        assert!(rk_long.abs() > 2.5 * sv_long, "RK4 {rk_long}, Verlet {sv_long}");
    }
}

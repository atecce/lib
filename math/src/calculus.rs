//! The calculus of fields, numerically: gradient, divergence, curl and the
//! Laplacian by central differences; line, surface and volume integrals by
//! Simpson's and midpoint rules. A field is any `Fn(Vec3) -> f64` (scalar)
//! or `Fn(Vec3) -> Vec3` (vector) on three-dimensional space; units, if
//! any, are the caller's.

use crate::vector::Vec3;

/// A scalar field: a value at each point.
pub trait ScalarField {
    fn at(&self, p: Vec3) -> f64;
}

impl<F: Fn(Vec3) -> f64> ScalarField for F {
    fn at(&self, p: Vec3) -> f64 { self(p) }
}

/// A vector field: a vector at each point.
pub trait VectorField {
    fn at(&self, p: Vec3) -> Vec3;
}

impl<F: Fn(Vec3) -> Vec3> VectorField for F {
    fn at(&self, p: Vec3) -> Vec3 { self(p) }
}

/// The step the first derivatives (gradient, divergence, curl) take by
/// default: small against a field that varies over lengths of order 10⁻²
/// or more, large against f64's rounding.
pub const H: f64 = 1e-5;

/// The step the Laplacian takes by default, larger than [`H`]. A central
/// first difference errs by about h² f‴ (truncation) plus ε f / h
/// (rounding, ε = 2⁻⁵² the unit roundoff), smallest near h ~ ε^(1/3), so
/// 1e-5 suits it. The second difference (f(x + h) − 2f(x) + f(x − h)) / h²
/// errs by about h² f⁗ / 12 plus ε f / h²: the rounding is divided by h²,
/// not h, and the best step moves up to h ~ ε^(1/4) ≈ 1e-4. At H = 1e-5
/// the rounding term dominates (6e-6 relative on a smooth test field,
/// math/bench); at 1e-4 the error is 3e-8.
pub const H_LAPLACIAN: f64 = 1e-4;

/// ∇f at `p` by central differences of step `h`: pointing up its steepest
/// slope.
pub fn gradient(f: &impl ScalarField, p: Vec3, h: f64) -> Vec3 {
    let d = |i: usize| (f.at(p + Vec3::axis(i) * h) - f.at(p - Vec3::axis(i) * h)) / (2.0 * h);
    Vec3::new(d(0), d(1), d(2))
}

/// ∂F_j/∂x_i at `p`, central differences.
fn partial(f: &impl VectorField, p: Vec3, i: usize, j: usize, h: f64) -> f64 {
    (f.at(p + Vec3::axis(i) * h).get(j) - f.at(p - Vec3::axis(i) * h).get(j)) / (2.0 * h)
}

/// ∇·F at `p`: its outflow a unit volume.
pub fn divergence(f: &impl VectorField, p: Vec3, h: f64) -> f64 {
    (0..3).map(|i| partial(f, p, i, i, h)).sum()
}

/// ∇×F at `p`: its circulation a unit area, right-handed.
pub fn curl(f: &impl VectorField, p: Vec3, h: f64) -> Vec3 {
    Vec3::new(
        partial(f, p, 1, 2, h) - partial(f, p, 2, 1, h),
        partial(f, p, 2, 0, h) - partial(f, p, 0, 2, h),
        partial(f, p, 0, 1, h) - partial(f, p, 1, 0, h),
    )
}

/// ∇²f at `p`: the sum of its unmixed second partials, by second central
/// differences of step `h` ([`H_LAPLACIAN`] by default, not [`H`]).
pub fn laplacian(f: &impl ScalarField, p: Vec3, h: f64) -> f64 {
    let c = f.at(p);
    (0..3).map(|i| (f.at(p + Vec3::axis(i) * h) - 2.0 * c + f.at(p - Vec3::axis(i) * h)) / (h * h)).sum()
}

/// ∫ F · dr along a curve r(t), t from 0 to 1, in `n` steps, each by
/// Simpson's rule on F · r′ (r′ by central differences inside the step).
/// A closed curve gives the circulation.
pub fn line_integral(f: &impl VectorField, curve: impl Fn(f64) -> Vec3, n: usize) -> f64 {
    let dt = 1.0 / n as f64;
    let integrand = |t: f64| {
        let e = dt * 1e-3;
        let tangent = (curve((t + e).min(1.0)) - curve((t - e).max(0.0))) / ((t + e).min(1.0) - (t - e).max(0.0));
        f.at(curve(t)).dot(tangent)
    };
    (0..n).map(|k| {
        let (a, b) = (k as f64 * dt, (k + 1) as f64 * dt);
        (b - a) / 6.0 * (integrand(a) + 4.0 * integrand((a + b) / 2.0) + integrand(b))
    }).sum()
}

/// ∫ F · dr along a polyline, each segment by Simpson's rule.
pub fn path_integral(f: &impl VectorField, path: &[Vec3]) -> f64 {
    path.windows(2).map(|w| {
        let (a, b) = (w[0], w[1]);
        (b - a).dot(f.at(a) + f.at((a + b) / 2.0) * 4.0 + f.at(b)) / 6.0
    }).sum()
}

/// ∬ F · dA over a surface r(u, v), u and v from 0 to 1, in an `nu` by
/// `nv` mesh: each cell's vector area is half the cross product of its
/// diagonals (exact for a flat quadrilateral), F taken at its centre. The
/// normal is r_u × r_v: the flux through it.
pub fn flux(f: &impl VectorField, surface: impl Fn(f64, f64) -> Vec3, nu: usize, nv: usize) -> f64 {
    let (du, dv) = (1.0 / nu as f64, 1.0 / nv as f64);
    let mut total = 0.0;
    for i in 0..nu {
        for j in 0..nv {
            let (u0, v0) = (i as f64 * du, j as f64 * dv);
            let (u1, v1) = (u0 + du, v0 + dv);
            let area = (surface(u1, v1) - surface(u0, v0)).cross(surface(u0, v1) - surface(u1, v0)) * 0.5;
            total += f.at(surface(u0 + du / 2.0, v0 + dv / 2.0)).dot(area);
        }
    }
    total
}

/// ∭ f dV over the box from `min` to `max`, `n` cells a side, by the
/// midpoint rule.
pub fn volume_integral(f: &impl ScalarField, min: Vec3, max: Vec3, n: usize) -> f64 {
    let d = (max - min) / n as f64;
    let cell = d.x * d.y * d.z;
    let mut total = 0.0;
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                total += f.at(min + Vec3::new((i as f64 + 0.5) * d.x, (j as f64 + 0.5) * d.y, (k as f64 + 0.5) * d.z));
            }
        }
    }
    total * cell
}

/// The outward flux of F through the box from `min` to `max`, its six
/// faces `n` cells a side.
pub fn box_flux(f: &impl VectorField, min: Vec3, max: Vec3, n: usize) -> f64 {
    let s = max - min;
    let mut total = 0.0;
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        for (at, sign) in [(max.get(axis), 1.0), (min.get(axis), -1.0)] {
            // r_u × r_v along +axis (a, b cyclic after it); the min face
            // flipped to point out.
            let face = |u: f64, v: f64| Vec3::ZERO.with(axis, at).with(a, min.get(a) + u * s.get(a)).with(b, min.get(b) + v * s.get(b));
            total += sign * flux(f, face, n, n);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(a: f64, b: f64, tol: f64) -> bool { (a - b).abs() <= tol * b.abs().max(1.0) }

    #[test]
    fn divergence_of_position_is_three() {
        let r = |p: Vec3| p;
        for p in [Vec3::ZERO, Vec3::new(1.0, -2.0, 0.5)] {
            assert!(close(divergence(&r, p, H), 3.0, 1e-8));
        }
    }

    #[test]
    fn curl_of_a_gradient_is_zero() {
        let f = |p: Vec3| p.x * p.x * p.y + (p.y * p.z).sin() + p.z.exp();
        let grad = |p: Vec3| gradient(&f, p, 1e-4);
        let c = curl(&grad, Vec3::new(0.3, -0.7, 0.2), 1e-3);
        assert!(c.norm() < 1e-5, "{c:?}");
    }

    #[test]
    fn divergence_of_a_curl_is_zero() {
        let a = |p: Vec3| Vec3::new(p.y * p.z, p.x.sin() * p.z, p.x * p.y * p.y);
        let c = |p: Vec3| curl(&a, p, 1e-4);
        assert!(divergence(&c, Vec3::new(0.4, 0.1, -0.3), 1e-3).abs() < 1e-5);
    }

    #[test]
    fn gradient_and_laplacian_of_r_squared() {
        let f = |p: Vec3| p.norm_squared();
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert!((gradient(&f, p, H) - p * 2.0).norm() < 1e-6);
        assert!(close(laplacian(&f, p, 1e-3), 6.0, 1e-5));
    }

    /// Stokes: the circulation of (−y, x, 0) around the unit circle is 2π,
    /// its curl (0, 0, 2) through the unit disc the same.
    #[test]
    fn stokes_on_the_unit_disc() {
        let f = |p: Vec3| Vec3::new(-p.y, p.x, 0.0);
        let around = line_integral(&f, |t| Vec3::new((2.0 * PI * t).cos(), (2.0 * PI * t).sin(), 0.0), 200);
        assert!(close(around, 2.0 * PI, 1e-6), "{around}");
        let c = |p: Vec3| curl(&f, p, H);
        let disc = |u: f64, v: f64| Vec3::new(u * (2.0 * PI * v).cos(), u * (2.0 * PI * v).sin(), 0.0);
        assert!(close(flux(&c, disc, 60, 120), 2.0 * PI, 1e-3));
        let square = [Vec3::new(1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0), Vec3::new(-1.0, 1.0, 0.0), Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0)];
        assert!(close(path_integral(&f, &square), 8.0, 1e-12), "2 × the square's area 4");
    }

    /// Gauss: the flux of r through a sphere of radius R is 4πR³, 3 × its
    /// volume; of (x², y, z) out of the unit cube, ∫(2x + 2) dV = 3.
    #[test]
    fn gauss_on_a_sphere_and_a_cube() {
        let r = |p: Vec3| p;
        let radius = 2.0;
        let sphere = |u: f64, v: f64| {
            let (theta, phi) = (PI * u, 2.0 * PI * v);
            Vec3::new(theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos()) * radius
        };
        assert!(close(flux(&r, sphere, 200, 400), 4.0 * PI * radius.powi(3), 1e-3));
        let f = |p: Vec3| Vec3::new(p.x * p.x, p.y, p.z);
        let div = |p: Vec3| divergence(&f, p, H);
        let (lo, hi) = (Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
        assert!(close(box_flux(&f, lo, hi, 40), 3.0, 1e-6));
        assert!(close(volume_integral(&div, lo, hi, 20), 3.0, 1e-6));
    }
}

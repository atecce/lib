//! Ordinary differential equations, numerically: the integral curves of a
//! vector field (its streamlines), by Runge–Kutta of the fourth order.

use crate::{calculus::VectorField, vector::Vec3};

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

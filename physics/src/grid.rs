//! A field sampled for drawing: its vectors on a regular 3D grid (arrows)
//! and its streamlines traced from seeds (Runge–Kutta, fourth order), the
//! shapes a headset renders in the room. Positions in metres; the vectors
//! in the field's own units.

use crate::{calculus::VectorField, Vec3};

/// A regular grid from `min` to `max` (metres), `n` points along each axis
/// (at least 1; a single point sits at the centre of that axis).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub min: Vec3,
    pub max: Vec3,
    pub n: [usize; 3],
}

impl Grid {
    /// The grid's points, x fastest, then y, then z.
    pub fn points(&self) -> Vec<Vec3> {
        let coord = |axis: usize, k: usize| {
            let (lo, hi, n) = (self.min.get(axis), self.max.get(axis), self.n[axis]);
            if n <= 1 { (lo + hi) / 2.0 } else { lo + (hi - lo) * k as f64 / (n - 1) as f64 }
        };
        let mut out = Vec::with_capacity(self.n.iter().product());
        for k in 0..self.n[2].max(1) {
            for j in 0..self.n[1].max(1) {
                for i in 0..self.n[0].max(1) {
                    out.push(Vec3::new(coord(0, i), coord(1, j), coord(2, k)));
                }
            }
        }
        out
    }

    /// The field at each point: (position, vector), x fastest.
    pub fn sample(&self, f: &impl VectorField) -> Vec<(Vec3, Vec3)> {
        self.points().into_iter().map(|p| (p, f.at(p))).collect()
    }
}

/// A streamline from `seed` (metres): the curve everywhere tangent to the
/// field, stepped `step` metres at a time along its direction (the field
/// normalised, so the step is a length whatever the field's strength), at
/// most `steps` steps, stopping where the field vanishes or leaves
/// `bounds`. Negative `step` traces it backwards.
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

    #[test]
    fn grid_points_and_samples() {
        let g = Grid { min: Vec3::ZERO, max: Vec3::new(1.0, 2.0, 0.0), n: [3, 2, 1] };
        let p = g.points();
        assert_eq!(p.len(), 6);
        assert_eq!(p[0], Vec3::ZERO);
        assert_eq!(p[2], Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(p[5], Vec3::new(1.0, 2.0, 0.0));
        let s = g.sample(&|q: Vec3| q * 2.0);
        assert_eq!(s[5].1, Vec3::new(2.0, 4.0, 0.0));
    }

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

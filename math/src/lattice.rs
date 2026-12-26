//! A regular lattice in three dimensions and a vector field sampled on it:
//! (point, vector) pairs, x fastest.

use crate::{calculus::VectorField, vector::Vec3};

/// A regular grid from `min` to `max`, `n` points along each axis (at
/// least 1; a single point sits at the centre of that axis).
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

    /// The field at each point: (point, vector), x fastest.
    pub fn sample(&self, f: &impl VectorField) -> Vec<(Vec3, Vec3)> {
        self.points().into_iter().map(|p| (p, f.at(p))).collect()
    }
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
}

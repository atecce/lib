//! Vectors in three dimensions: positions (m), fields (T, V/m, W/m²),
//! whatever the caller's quantity, in a right-handed frame.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A vector in three dimensions; its units are its quantity's (a position
/// in metres, a magnetic field in teslas, an electric field in volts a
/// metre).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const X: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Vec3 { Vec3 { x, y, z } }

    /// The dot product: |a| |b| cos θ, in the product of the two units.
    pub fn dot(self, o: Vec3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }

    /// The cross product, right-handed: X × Y = Z.
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    /// The length, in the vector's units.
    pub fn norm(self) -> f64 { self.dot(self).sqrt() }

    pub fn norm_squared(self) -> f64 { self.dot(self) }

    /// The unit vector along it; zero for the zero vector.
    pub fn unit(self) -> Vec3 {
        let n = self.norm();
        if n == 0.0 { Vec3::ZERO } else { self / n }
    }

    /// The distance between two positions, metres.
    pub fn distance(self, o: Vec3) -> f64 { (self - o).norm() }

    /// The part of `self` along `axis` (any length).
    pub fn along(self, axis: Vec3) -> Vec3 {
        let u = axis.unit();
        u * self.dot(u)
    }

    /// The part of `self` across `axis`: `self` less its part along it.
    pub fn across(self, axis: Vec3) -> Vec3 { self - self.along(axis) }

    /// Component by index: 0 x, 1 y, 2 z.
    pub fn get(self, i: usize) -> f64 {
        match i { 0 => self.x, 1 => self.y, 2 => self.z, _ => panic!("Vec3 has three components, not {}", i + 1) }
    }

    /// The vector with one component set.
    pub fn with(self, i: usize, v: f64) -> Vec3 {
        let mut o = self;
        match i { 0 => o.x = v, 1 => o.y = v, 2 => o.z = v, _ => panic!("Vec3 has three components, not {}", i + 1) }
        o
    }

    /// The unit vector of an axis: 0 X, 1 Y, 2 Z.
    pub fn axis(i: usize) -> Vec3 { Vec3::ZERO.with(i, 1.0) }
}

impl Add for Vec3 { type Output = Vec3; fn add(self, o: Vec3) -> Vec3 { Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for Vec3 { type Output = Vec3; fn sub(self, o: Vec3) -> Vec3 { Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Neg for Vec3 { type Output = Vec3; fn neg(self) -> Vec3 { Vec3::new(-self.x, -self.y, -self.z) } }
impl Mul<f64> for Vec3 { type Output = Vec3; fn mul(self, k: f64) -> Vec3 { Vec3::new(self.x * k, self.y * k, self.z * k) } }
impl Mul<Vec3> for f64 { type Output = Vec3; fn mul(self, v: Vec3) -> Vec3 { v * self } }
impl Div<f64> for Vec3 { type Output = Vec3; fn div(self, k: f64) -> Vec3 { Vec3::new(self.x / k, self.y / k, self.z / k) } }
impl AddAssign for Vec3 { fn add_assign(&mut self, o: Vec3) { *self = *self + o } }
impl SubAssign for Vec3 { fn sub_assign(&mut self, o: Vec3) { *self = *self - o } }
impl std::iter::Sum for Vec3 { fn sum<I: Iterator<Item = Vec3>>(it: I) -> Vec3 { it.fold(Vec3::ZERO, |a, b| a + b) } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products() {
        assert_eq!(Vec3::X.cross(Vec3::Y), Vec3::Z);
        assert_eq!(Vec3::Y.cross(Vec3::Z), Vec3::X);
        assert_eq!(Vec3::Z.cross(Vec3::X), Vec3::Y);
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(-4.0, 5.0, 0.5);
        assert_eq!(a.dot(b), -4.0 + 10.0 + 1.5);
        assert!(a.cross(b).dot(a).abs() < 1e-12 && a.cross(b).dot(b).abs() < 1e-12);
        assert_eq!(Vec3::new(3.0, 4.0, 0.0).norm(), 5.0);
        assert_eq!(Vec3::ZERO.unit(), Vec3::ZERO);
        let p = Vec3::new(1.0, 1.0, 1.0);
        assert_eq!(p.along(Vec3::Z * 7.0), Vec3::Z);
        assert_eq!(p.across(Vec3::Z), Vec3::new(1.0, 1.0, 0.0));
    }
}

//! Heaviside's condensation, a historical layer beside Maxwell's (1865)
//! (`crate::maxwell_1865`), never in its place: Oliver Heaviside,
//! "Electromagnetic Induction and its Propagation" (The Electrician, 1885
//! onward), as reprinted in his Electrical Papers, vol. 1 (1892), pp.
//! 447–452 and 489. Where Maxwell writes twenty equations in twenty
//! quantities, component by component, with the electromagnetic momentum
//! F, G, H and the potential Ψ among them, Heaviside writes vectors and
//! leaves the potentials out: two "connections between E and H", his (22)
//! and (23), and two divergences, his (36) div B = 0 and div D = ρ (p. 489,
//! unnumbered).
//!
//! His letters: E, H the electric and magnetic force; e, h the impressed
//! forces; Γ the true current ("Maxwell's true current", p. 447); G the
//! magnetic current; B = μH; D = cE/4π; k, c, g, μ the conductivity,
//! capacity, magnetic conductivity ("may be put = 0", p. 449) and
//! permeability; ρ the density of electrification. Units as Maxwell's.
//! Each function returns the left side less the right, zero where his
//! equation holds. His printed lines are in data/heaviside_1892.tsv.

use crate::Vec3;
use crate::calculus::{curl, divergence, H};
use std::f64::consts::PI;

/// The step d/dt (his dot) takes.
pub const DT: f64 = 1e-5;

fn dot(v: &impl Fn(Vec3, f64) -> Vec3, x: Vec3, t: f64) -> Vec3 {
    (v(x, t + DT) - v(x, t - DT)) / (2.0 * DT)
}

/// (22), p. 449: curl (H − h) = 4πΓ = 4πkE + cĖ. Returns curl (H − h) −
/// 4πkE − cĖ.
#[allow(clippy::too_many_arguments)]
pub fn first_connection_22(
    magnetic: &impl Fn(Vec3, f64) -> Vec3,
    impressed_h: &impl Fn(Vec3, f64) -> Vec3,
    electric: &impl Fn(Vec3, f64) -> Vec3,
    k: f64,
    c: f64,
    x: Vec3,
    t: f64,
) -> Vec3 {
    curl(&|y| magnetic(y, t) - impressed_h(y, t), x, H) - electric(x, t) * (4.0 * PI * k) - dot(electric, x, t) * c
}

/// (23), p. 449: curl (e − E) = 4πG = 4πgH + μḢ. Returns curl (e − E) −
/// 4πgH − μḢ.
#[allow(clippy::too_many_arguments)]
pub fn second_connection_23(
    impressed_e: &impl Fn(Vec3, f64) -> Vec3,
    electric: &impl Fn(Vec3, f64) -> Vec3,
    magnetic: &impl Fn(Vec3, f64) -> Vec3,
    g: f64,
    mu: f64,
    x: Vec3,
    t: f64,
) -> Vec3 {
    curl(&|y| impressed_e(y, t) - electric(y, t), x, H) - magnetic(x, t) * (4.0 * PI * g) - dot(magnetic, x, t) * mu
}

/// (36), p. 452: div B = 0, B = μH.
pub fn div_b_36(mu: f64, magnetic: &impl Fn(Vec3, f64) -> Vec3, x: Vec3, t: f64) -> f64 {
    divergence(&|y| magnetic(y, t) * mu, x, H)
}

/// p. 489: div D = ρ, D = cE/4π. Returns div D − ρ.
pub fn div_d(c: f64, electric: &impl Fn(Vec3, f64) -> Vec3, rho: &impl Fn(Vec3, f64) -> f64, x: Vec3, t: f64) -> f64 {
    divergence(&|y| electric(y, t) * (c / (4.0 * PI)), x, H) - rho(x, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = include_str!("../data/heaviside_1892.tsv");
    const DOCUMENTS: &str = include_str!("../data/documents.tsv");

    #[test]
    fn every_line_is_in_its_quote() {
        assert!(DOCUMENTS.lines().any(|l| l.starts_with("heaviside-1892-ep1\t")));
        let rows: Vec<Vec<&str>> = TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
        assert_eq!(rows.len(), 9);
        for f in &rows {
            assert_eq!(f.len(), 7, "{f:?}");
            assert_eq!(f[3], "heaviside-1892-ep1");
            assert!(f[5].contains(f[2]), "{} not in {}", f[2], f[5]);
        }
        // His four: two curls, two divergences.
        let eqs: Vec<&str> = rows.iter().filter(|f| f[0] == "eq").map(|f| f[1]).collect();
        for n in ["22", "23", "36", "div D"] { assert!(eqs.contains(&n), "{n}") }
    }

    /// A plane wave in a non-conducting medium (k = g = 0, no impressed
    /// force), E along x and H along y, both cos(κz − ωt): (22) and (23)
    /// hold together only if κ² = μcω², a speed ω/κ = 1/√(μc); the two
    /// divergences vanish.
    #[test]
    fn a_plane_wave() {
        let (mu, c, omega): (f64, f64, f64) = (1.3, 0.7, 2.0);
        let kappa = omega * (mu * c).sqrt();
        let amp = c * omega / kappa;
        let e = move |x: Vec3, t: f64| Vec3::new((kappa * x.z - omega * t).cos(), 0.0, 0.0);
        let h = move |x: Vec3, t: f64| Vec3::new(0.0, amp * (kappa * x.z - omega * t).cos(), 0.0);
        let none = |_: Vec3, _: f64| Vec3::ZERO;
        let no_rho = |_: Vec3, _: f64| 0.0;
        for (x, t) in [(Vec3::new(0.1, 0.2, 0.3), 0.0), (Vec3::new(-1.0, 0.5, 2.0), 1.7)] {
            assert!(first_connection_22(&h, &none, &e, 0.0, c, x, t).norm() < 1e-6);
            assert!(second_connection_23(&none, &e, &h, 0.0, mu, x, t).norm() < 1e-6);
            assert!(div_b_36(mu, &h, x, t).abs() < 1e-9);
            assert!(div_d(c, &e, &no_rho, x, t).abs() < 1e-9);
        }
        assert!((omega / kappa - 1.0 / (mu * c).sqrt()).abs() < 1e-12);
        // Any other speed breaks (22).
        let slow = move |x: Vec3, t: f64| Vec3::new(0.0, amp * (1.1 * kappa * x.z - omega * t).cos(), 0.0);
        assert!(first_connection_22(&slow, &none, &e, 0.0, c, Vec3::new(0.1, 0.2, 0.3), 0.0).norm() > 1e-2);
    }
}

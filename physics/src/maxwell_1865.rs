//! Maxwell's General Equations of the Electromagnetic Field, after J. Clerk
//! Maxwell, "A Dynamical Theory of the Electromagnetic Field", Phil. Trans.
//! R. Soc. Lond. 155 (1865), 459–512, Part III (§§ 53–70, pp. 480–486):
//! twenty equations, (A) to (H), in twenty variable quantities.
//!
//! Three layers, kept apart:
//!
//! 1. **His**, the canon (this module's functions): each of his equations
//!    in his letters and his units (electromagnetic, the 4π's his), as a
//!    residual, the left side less the right, zero where the equation
//!    holds. F, G, H are his electromagnetic momentum (today's vector
//!    potential); α, β, γ the magnetic force; P, Q, R the electromotive
//!    force; p, q, r the conduction currents and p′, q′, r′ the total; f,
//!    g, h the electric displacement; e the free electricity; Ψ the electric
//!    potential; μ, k, ϱ the coefficients of magnetic induction, electric
//!    elasticity and specific resistance. His printed lines, with page and
//!    the misprints noted, are in data/maxwell_1865.tsv; the tests read
//!    them. His signs stay as printed: (F) P = −ϱp and (G) e + df/dx +
//!    dg/dy + dh/dz = 0, both opposite to today's, are his.
//! 2. **Heaviside's**, beside it (`crate::heaviside`): his condensation into
//!    two curl equations and two divergences, a later notation, not
//!    Maxwell's.
//! 3. **Ours** (the tests' `ours` module): the fields `crate::em` computes,
//!    in SI, checked numerically against the equations they answer to, each
//!    keyed to his letter.
//!
//! A quantity with direction is a function of place and time returning its
//! three components (his x, y, z); a scalar, of place and time returning a
//! number. d/dx, d/dy, d/dz are taken by `math::calculus` with step
//! `calculus::H`; d/dt by central differences with step [`DT`].

use crate::Vec3;
use crate::calculus::{curl, divergence, gradient, H};
use std::f64::consts::PI;

/// The step d/dt takes (in the fields' unit of time).
pub const DT: f64 = 1e-5;

/// d/dt of a directed quantity at (x, t).
fn rate(v: &impl Fn(Vec3, f64) -> Vec3, x: Vec3, t: f64) -> Vec3 {
    (v(x, t + DT) - v(x, t - DT)) / (2.0 * DT)
}

/// (A), p. 480, Total Currents: p′ = p + df/dt, q′ = q + dg/dt, r′ = r +
/// dh/dt. Returns (p′ − p − df/dt, q′ − q − dg/dt, r′ − r − dh/dt).
pub fn a_total_currents(
    pqr: &impl Fn(Vec3, f64) -> Vec3,
    fgh: &impl Fn(Vec3, f64) -> Vec3,
    pqr_total: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> Vec3 {
    pqr_total(x, t) - pqr(x, t) - rate(fgh, x, t)
}

/// (B), p. 482, Magnetic Force: μα = dH/dy − dG/dz, μβ = dF/dz − dH/dx,
/// μγ = dG/dx − dF/dy. Returns μ(α, β, γ) less those right sides.
pub fn b_magnetic_force(
    mu: f64,
    alpha_beta_gamma: &impl Fn(Vec3, f64) -> Vec3,
    momentum_fgh: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> Vec3 {
    alpha_beta_gamma(x, t) * mu - curl(&|y| momentum_fgh(y, t), x, H)
}

/// (C), p. 482, Electric Currents: dγ/dy − dβ/dz = 4πp′, dα/dz − dγ/dx =
/// 4πq′, dβ/dx − dα/dy = 4πr′. Returns those left sides less 4π(p′, q′,
/// r′). With no current, his first line (printed "dy − dβ/dz = 0", the dγ
/// lost) and its fellows.
pub fn c_currents(
    alpha_beta_gamma: &impl Fn(Vec3, f64) -> Vec3,
    pqr_total: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> Vec3 {
    curl(&|y| alpha_beta_gamma(y, t), x, H) - pqr_total(x, t) * (4.0 * PI)
}

/// (D), p. 484, Electromotive Force, on a conductor moving with velocity
/// (dx/dt, dy/dt, dz/dt):
///
///   P = μ(γ dy/dt − β dz/dt) − dF/dt − dΨ/dx,
///   Q = μ(α dz/dt − γ dx/dt) − dG/dt − dΨ/dy,
///   R = μ(β dx/dt − α dy/dt) − dH/dt − dΨ/dz.
///
/// Returns (P, Q, R) less those right sides. At rest it is (35), p. 483;
/// with F, G, H steady too, P = −dΨ/dx, … (§ 79, p. 490).
#[allow(clippy::too_many_arguments)]
pub fn d_electromotive_force(
    pqr_force: &impl Fn(Vec3, f64) -> Vec3,
    mu: f64,
    alpha_beta_gamma: &impl Fn(Vec3, f64) -> Vec3,
    velocity: Vec3,
    momentum_fgh: &impl Fn(Vec3, f64) -> Vec3,
    psi: &impl Fn(Vec3, f64) -> f64,
    x: Vec3,
    t: f64,
) -> Vec3 {
    let (a, v) = (alpha_beta_gamma(x, t), velocity);
    let motion = Vec3::new(a.z * v.y - a.y * v.z, a.x * v.z - a.z * v.x, a.y * v.x - a.x * v.y) * mu;
    pqr_force(x, t) - (motion - rate(momentum_fgh, x, t) - gradient(&|y| psi(y, t), x, H))
}

/// (E), p. 485, Electric Elasticity: P = kf, Q = kg, R = kh. Returns
/// (P − kf, Q − kg, R − kh).
pub fn e_electric_elasticity(
    pqr_force: &impl Fn(Vec3, f64) -> Vec3,
    k: f64,
    fgh: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> Vec3 {
    pqr_force(x, t) - fgh(x, t) * k
}

/// (F), p. 485, Electric Resistance, as printed: P = −ϱp, Q = −ϱq, R = −ϱr.
/// Returns (P + ϱp, Q + ϱq, R + ϱr). The minus is his.
pub fn f_electric_resistance(
    pqr_force: &impl Fn(Vec3, f64) -> Vec3,
    rho: f64,
    pqr: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> Vec3 {
    pqr_force(x, t) + pqr(x, t) * rho
}

/// (G), p. 485, Free Electricity, as printed: e + df/dx + dg/dy + dh/dz =
/// 0. Returns its left side.
pub fn g_free_electricity(
    e: &impl Fn(Vec3, f64) -> f64,
    fgh: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> f64 {
    e(x, t) + divergence(&|y| fgh(y, t), x, H)
}

/// (H), p. 485, Continuity: de/dt + dp/dx + dq/dy + dr/dz = 0. Returns its
/// left side.
pub fn h_continuity(
    e: &impl Fn(Vec3, f64) -> f64,
    pqr: &impl Fn(Vec3, f64) -> Vec3,
    x: Vec3,
    t: f64,
) -> f64 {
    (e(x, t + DT) - e(x, t - DT)) / (2.0 * DT) + divergence(&|y| pqr(y, t), x, H)
}

/// The paper as printed: every line data/maxwell_1865.tsv transcribes,
/// checked against its quote and counted as he counts (twenty quantities,
/// twenty equations); then his equations on fields that satisfy them.
#[cfg(test)]
mod canon {
    use super::*;
    use std::collections::HashMap;

    const TABLE: &str = include_str!("../data/maxwell_1865.tsv");
    const DOCUMENTS: &str = include_str!("../data/documents.tsv");

    struct Line { value: String, page: u32, quote: String, note: String }

    fn lines() -> HashMap<(String, String), Line> {
        let rows: Vec<_> = TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "{l}");
            assert_eq!(f[3], "maxwell-1865");
            ((f[0].to_string(), f[1].to_string()), Line {
                value: f[2].to_string(),
                page: f[4].parse().unwrap(),
                quote: f[5].to_string(),
                note: f[6].to_string(),
            })
        }).collect();
        let n = rows.len();
        let t: HashMap<_, _> = rows.into_iter().collect();
        assert_eq!(t.len(), n, "a key repeats");
        t
    }

    #[test]
    fn every_line_is_in_its_quote() {
        assert!(DOCUMENTS.lines().any(|l| l.starts_with("maxwell-1865\t")));
        let t = lines();
        assert_eq!(t.len(), 64);
        for ((s, f), l) in &t {
            assert!(l.quote.contains(&l.value), "{s} {f}: {} not in {}", l.value, l.quote);
            // Part III runs from p. 480; the citation of Green is on p. 490.
            assert!((480..=490).contains(&l.page), "{s} {f}: p. {}", l.page);
        }
    }

    /// § 70, pp. 485–486: "twenty variable quantities" and "twenty
    /// equations", (A) to (H), three each but (G) and (H), one each.
    #[test]
    fn twenty_quantities_twenty_equations() {
        let t = lines();
        assert_eq!(t[&("count".into(), "variables".into())].value, "twenty variable");
        assert_eq!(t[&("count".into(), "equations".into())].value, "twenty equations");
        // His list of the quantities, p. 486: letters separated by spaces.
        let letters: Vec<String> = (1..=8)
            .flat_map(|i| t[&("variables".into(), i.to_string())].value.split(' ').map(str::to_string).collect::<Vec<_>>())
            .collect();
        assert_eq!(letters.len(), 20, "{letters:?}");
        assert_eq!(letters.join(" "), "F G H α β γ P Q R p q r f g h p′ q′ r′ e Ψ");
        // The equations, component by component.
        let equations: Vec<_> = t.keys().filter(|(s, f)| s.len() == 1 && ["1", "2", "3"].contains(&f.as_str())).collect();
        assert_eq!(equations.len(), 20);
        for (letter, n) in [("A", 3), ("B", 3), ("C", 3), ("D", 3), ("E", 3), ("F", 3), ("G", 1), ("H", 1)] {
            assert_eq!(equations.iter().filter(|(s, _)| s == letter).count(), n, "({letter})");
            assert!(t.contains_key(&("summary".to_string(), letter.to_string())), "({letter}) in his summary");
        }
    }

    /// The misprints and his signs that differ from today's: each carries a
    /// note, and the value stays as printed.
    #[test]
    fn misprints_noted_not_corrected() {
        let t = lines();
        let at = |s: &str, f: &str| &t[&(s.to_string(), f.to_string())];
        assert_eq!(at("C", "0").value, "dy−dβ/dz=0;");
        assert_eq!(at("def", "F").value, "F, G, II");
        assert_eq!(at("cites", "(8)").value, "by the equations of Magnetic Force (8),");
        assert_eq!(at("F", "1").value, "P=−ϱp,");
        assert_eq!(at("G", "1").value, "e+df/dx+dg/dy+dh/dz=0.");
        for (s, f) in [("C", "0"), ("def", "F"), ("30", "1"), ("cites", "(8)"), ("36", "1"), ("D", "1"), ("F", "1"), ("G", "1")] {
            assert!(!at(s, f).note.is_empty(), "{s} {f}");
        }
        // The one theorem he cites by name.
        assert!(at("cites", "Green").quote.contains("GREEN has proved (Essay, p. 10)"));
    }

    fn zero(v: Vec3, scale: f64) -> bool { v.norm() <= 1e-6 * scale }

    /// A long straight conductor along z at rest, steady, its current
    /// uniform inside (μ = 1): all twenty equations hold, as printed. Inside,
    /// r′ = r = c, α = −2πcy, β = 2πcx (so (C), 4πc); H = −πc(x² + y²)
    /// (so (B)); Ψ = −R₀z drives R = R₀ (D); h = R₀/k (E); and by (F) as
    /// printed, c = −R₀/ϱ: the current runs against R.
    #[test]
    fn a_steady_wire_satisfies_all_twenty() {
        let (r0, k, rho) = (2.0, 3.0, 0.5);
        let c = -r0 / rho;
        let pqr = |_: Vec3, _: f64| Vec3::new(0.0, 0.0, c);
        let fgh = |_: Vec3, _: f64| Vec3::new(0.0, 0.0, r0 / k);
        let abg = |x: Vec3, _: f64| Vec3::new(-2.0 * PI * c * x.y, 2.0 * PI * c * x.x, 0.0);
        let momentum = |x: Vec3, _: f64| Vec3::new(0.0, 0.0, -PI * c * (x.x * x.x + x.y * x.y));
        let force = |_: Vec3, _: f64| Vec3::new(0.0, 0.0, r0);
        let psi = |x: Vec3, _: f64| -r0 * x.z;
        let e = |_: Vec3, _: f64| 0.0;
        for x in [Vec3::new(0.1, 0.2, 0.0), Vec3::new(-0.3, 0.05, 1.0)] {
            let s = 4.0 * PI * c.abs();
            assert!(zero(a_total_currents(&pqr, &fgh, &pqr, x, 0.0), s));
            assert!(zero(b_magnetic_force(1.0, &abg, &momentum, x, 0.0), s));
            assert!(zero(c_currents(&abg, &pqr, x, 0.0), s));
            assert!(zero(d_electromotive_force(&force, 1.0, &abg, Vec3::ZERO, &momentum, &psi, x, 0.0), r0));
            assert!(zero(e_electric_elasticity(&force, k, &fgh, x, 0.0), r0));
            assert!(zero(f_electric_resistance(&force, rho, &pqr, x, 0.0), r0));
            assert!(g_free_electricity(&e, &fgh, x, 0.0).abs() < 1e-9);
            assert!(h_continuity(&e, &pqr, x, 0.0).abs() < 1e-9);
        }
        // Today's Ohm (P = ϱp) would leave (F) 2R₀ out.
        assert!((f_electric_resistance(&force, rho, &|x, t| -pqr(x, t), Vec3::ZERO, 0.0).z - 2.0 * r0).abs() < 1e-12);
    }

    /// (D)'s first term, (36), p. 484: a conductor moving along y through
    /// uniform μγ has P = μγ dy/dt, perpendicular to the motion and to the
    /// lines of force ("the area of the parallelogram", p. 484).
    #[test]
    fn a_moving_conductor() {
        let (mu, gamma, v) = (1.5, 2.0, 0.3);
        let abg = |_: Vec3, _: f64| Vec3::new(0.0, 0.0, gamma);
        // F, G, H of uniform μγ, by (B): F = −μγy/2, G = μγx/2.
        let momentum = |x: Vec3, _: f64| Vec3::new(-mu * gamma * x.y / 2.0, mu * gamma * x.x / 2.0, 0.0);
        let force = |_: Vec3, _: f64| Vec3::new(mu * gamma * v, 0.0, 0.0);
        let psi = |_: Vec3, _: f64| 0.0;
        let x = Vec3::new(0.4, -0.2, 0.1);
        assert!(zero(b_magnetic_force(mu, &abg, &momentum, x, 0.0), mu * gamma));
        assert!(zero(d_electromotive_force(&force, mu, &abg, Vec3::new(0.0, v, 0.0), &momentum, &psi, x, 0.0), mu * gamma * v));
    }

    /// (G)'s sign, as printed, against (A), (C) and (H): displacement f =
    /// s(t)x growing in a region whose conduction current p = −ṡx cancels
    /// it (p′ = 0, so (A) and (C) hold with no magnetic force). (H) then
    /// asks e = s, (G) as printed e = −s: both hold only while s is
    /// constant. With e = +(df/dx + dg/dy + dh/dz), today's sign, (H) holds
    /// for any s(t). His (G) stands as printed; the table's note says this.
    #[test]
    fn g_as_printed_against_h() {
        let s = |t: f64| 1.0 + 0.5 * t;
        let fgh = move |x: Vec3, t: f64| Vec3::new(s(t) * x.x, 0.0, 0.0);
        let pqr = |x: Vec3, _: f64| Vec3::new(-0.5 * x.x, 0.0, 0.0);
        let none = |_: Vec3, _: f64| Vec3::ZERO;
        let x = Vec3::new(0.2, 0.1, -0.3);
        let t = 0.7;
        assert!(zero(a_total_currents(&pqr, &fgh, &none, x, t), 1.0));
        assert!(zero(c_currents(&none, &none, x, t), 1.0));
        // e from (G) as printed: (G) holds, (H) misses by −2ṡ.
        let printed = move |_: Vec3, t: f64| -s(t);
        assert!(g_free_electricity(&printed, &fgh, x, t).abs() < 1e-9);
        assert!((h_continuity(&printed, &pqr, x, t) - (-1.0)).abs() < 1e-6);
        // e with today's sign: (H) holds, (G) as printed misses by 2s.
        let today = move |_: Vec3, t: f64| s(t);
        assert!(h_continuity(&today, &pqr, x, t).abs() < 1e-6);
        assert!((g_free_electricity(&today, &fgh, x, t) - 2.0 * s(t)).abs() < 1e-6);
    }
}

/// Ours: the steady fields `crate::em` computes, in SI, checked numerically
/// away from their sources against the equations they answer to, each keyed
/// to Maxwell's letter. His μ(α, β, γ) answers to B, (P, Q, R) to E, his
/// 4π(p′, q′, r′) to μ₀J, his e to the charge density (with ε₀); his units
/// aren't SI, so the checks are of form, not of his constants. What these
/// integral checks lean on (the theorems of Gauss, Green and Stokes)
/// belongs to `math`, not here.
#[cfg(test)]
mod ours {
    use crate::calculus::{box_flux, curl, divergence, line_integral, H};
    use crate::em::{electric, magnetic, polyline, Segment, EPSILON_0, MU_0};
    use crate::Vec3;
    use std::f64::consts::PI;

    /// A closed square circuit, 0.2 m a side in the plane z = 0, 1 A, and
    /// 1 nC/m along it.
    fn square() -> Vec<Segment> {
        let c = [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1), (-0.1, -0.1)];
        polyline(&c.map(|(x, y)| Vec3::new(x, y, 0.0)), 1.0, 1e-9)
    }

    /// Points off the conductors, 2–20 cm from them.
    fn points() -> [Vec3; 5] {
        [Vec3::new(0.0, 0.0, 0.05), Vec3::new(0.13, 0.02, 0.01), Vec3::new(-0.05, 0.3, -0.04), Vec3::new(0.02, -0.07, 0.15), Vec3::new(0.25, 0.25, 0.1)]
    }

    /// The vector potential of a straight segment carrying I, in closed
    /// form: (μ₀I/4π) û ln((r₁ + r₂ + L)/(r₁ + r₂ − L)), r₁ and r₂ the
    /// distances to its ends. Maxwell's F, G, H in SI; in this layer only.
    fn potential(s: &Segment, p: Vec3) -> Vec3 {
        let (r1, r2, l) = (p.distance(s.a), p.distance(s.b), s.length());
        (s.b - s.a).unit() * (MU_0 * s.current / (4.0 * PI) * ((r1 + r2 + l) / (r1 + r2 - l)).ln())
    }

    /// (B): B is the curl of F, G, H (with μ = 1), so it has no divergence.
    /// Off the circuit, |div B| r / |B| < 10⁻⁶ (r the distance to the
    /// nearest conductor, 2 cm or more), and curl A matches Biot–Savart's B
    /// to 10⁻⁶ of |B|; the outward flux of B through a 4 cm box is under
    /// 10⁻⁶ of the flux through one face.
    #[test]
    fn b_magnetic_force_div_b_is_zero() {
        let w = square();
        let b = |p: Vec3| magnetic(&w, p);
        let a = |p: Vec3| w.iter().map(|s| potential(s, p)).sum::<Vec3>();
        for p in points() {
            let size = b(p).norm();
            assert!(divergence(&b, p, H).abs() * 0.02 < 1e-6 * size, "div B at {p:?}: {}", divergence(&b, p, H));
            let ca = curl(&a, p, H);
            assert!((ca - b(p)).norm() < 1e-6 * size, "curl A {ca:?} against B {:?}", b(p));
        }
        let (lo, hi) = (Vec3::new(0.08, -0.02, 0.01), Vec3::new(0.12, 0.02, 0.05));
        let face = b(Vec3::new(0.1, 0.0, 0.03)).norm() * 0.04 * 0.04;
        // The midpoint rule's own error, falling as the cell's area (a
        // quarter for each halving): no flux left in the limit.
        let (coarse, fine) = (box_flux(&b, lo, hi, 80), box_flux(&b, lo, hi, 160));
        assert!(fine.abs() < 1e-6 * face, "{fine} against a face's {face}");
        assert!((coarse / fine - 4.0).abs() < 0.1, "{coarse} then {fine}");
    }

    /// (C), with no current (his first line, p. 482): off the conductors
    /// curl B = 0, to 10⁻⁶ of |B|/r. With a current, (31)'s cycle 4πc (p.
    /// 482) is the circulation μ₀I: round a circle linking one side of the
    /// circuit, ∮ B · dl = μ₀I to 10⁻⁶; round one not linking it, 0 to 10⁻⁹
    /// of μ₀I.
    #[test]
    fn c_currents_circulation_is_mu0_i() {
        let w = square();
        let b = |p: Vec3| magnetic(&w, p);
        for p in points() {
            assert!(curl(&b, p, H).norm() * 0.02 < 1e-6 * b(p).norm(), "curl B at {p:?}: {:?}", curl(&b, p, H));
        }
        // Round the side x = 0.1, radius 2 cm, in the plane y = 0,
        // right-handed about +y (the current's direction there).
        let linking = |t: f64| { let a = 2.0 * PI * t; Vec3::new(0.1 + 0.02 * a.sin(), 0.0, 0.02 * a.cos()) };
        let ring = line_integral(&b, linking, 2000);
        assert!((ring - MU_0).abs() < 1e-6 * MU_0, "{ring} against μ₀I = {MU_0}");
        let apart = |t: f64| { let a = 2.0 * PI * t; Vec3::new(0.3 + 0.02 * a.sin(), 0.0, 0.02 * a.cos()) };
        assert!(line_integral(&b, apart, 2000).abs() < 1e-9 * MU_0);
    }

    /// (D) at rest and steady, P = −dΨ/dx, … (§ 79, p. 490): E is a
    /// gradient, so curl E = 0 off the charges, to 10⁻⁶ of |E|/r.
    #[test]
    fn d_electromotive_force_steady_curl_e_is_zero() {
        let w = square();
        let e = |p: Vec3| electric(&w, p);
        for p in points() {
            assert!(curl(&e, p, H).norm() * 0.02 < 1e-6 * e(p).norm(), "curl E at {p:?}: {:?}", curl(&e, p, H));
        }
    }

    /// (G), with (E) (P = kf in free space, k = 1/ε₀ in SI): no free
    /// electricity off the conductors, so div E = 0 there, to 10⁻⁶ of
    /// |E|/r. Round charge, the box flux of E is the charge enclosed over
    /// ε₀ (today's sign; his (G) prints e with the other), to 10⁻³.
    #[test]
    fn g_free_electricity_div_e() {
        let w = square();
        let e = |p: Vec3| electric(&w, p);
        for p in points() {
            assert!(divergence(&e, p, H).abs() * 0.02 < 1e-6 * e(p).norm(), "div E at {p:?}: {}", divergence(&e, p, H));
        }
        // A box round the side x = 0.1 from y = −0.05 to 0.05: 0.1 m of
        // 1 nC/m inside.
        let (lo, hi) = (Vec3::new(0.08, -0.05, -0.02), Vec3::new(0.12, 0.05, 0.02));
        let q = 0.1 * 1e-9;
        let f = box_flux(&e, lo, hi, 200);
        assert!((f - q / EPSILON_0).abs() < 1e-3 * q / EPSILON_0, "{f} against {}", q / EPSILON_0);
    }
}

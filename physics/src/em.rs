//! Electromagnetism in SI units, for steady (DC) currents and charges:
//! the magnetic field of straight segments by Biot–Savart, the electric
//! field of uniformly charged segments, a two-conductor line's charge from
//! its voltage, and the Poynting vector, the energy's flow through the
//! fields (Feynman, Lectures II, ch. 27: the energy runs beside the wires,
//! not in them, and pours into a resistor from the outside).
//!
//! Positions in metres, currents in amperes, charge per length in coulombs
//! a metre, voltages in volts; fields in teslas (B) and volts a metre (E);
//! the Poynting vector in watts a square metre.

use crate::Vec3;
use std::f64::consts::PI;

/// The magnetic constant μ₀, N/A² (H/m): 4π × 10⁻⁷, as before the 2019
/// redefinition, within 10⁻⁹ of today's measured value.
pub const MU_0: f64 = 4.0e-7 * PI;
/// The speed of light in vacuum, m/s (exact).
pub const C: f64 = 299_792_458.0;
/// The electric constant ε₀ = 1/(μ₀c²), F/m.
pub const EPSILON_0: f64 = 1.0 / (MU_0 * C * C);
/// 1/(4πε₀), N·m²/C².
pub const COULOMB: f64 = 1.0 / (4.0 * PI * EPSILON_0);

/// A straight conductor from `a` to `b` (metres) carrying `current`
/// (amperes, positive from a to b) and a uniform `charge` per length
/// (coulombs a metre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub a: Vec3,
    pub b: Vec3,
    pub current: f64,
    pub charge: f64,
}

impl Segment {
    /// Where `p` sits against the segment: its unit direction, `p`'s
    /// distance along it from `a` (metres) and its perpendicular offset
    /// from the line (a vector, metres).
    fn frame(&self, p: Vec3) -> (Vec3, f64, Vec3) {
        let u = (self.b - self.a).unit();
        let r = p - self.a;
        let z = r.dot(u);
        (u, z, r - u * z)
    }

    pub fn length(&self) -> f64 { self.a.distance(self.b) }

    /// B at `p` (teslas), Biot–Savart's closed form for a straight
    /// segment: μ₀I/(4πρ) (cos θ₁ − cos θ₂) around the line, θ the angles
    /// from the segment's direction to the lines from its ends to `p`. Zero
    /// on the line itself (a filament's field is singular there).
    pub fn magnetic(&self, p: Vec3) -> Vec3 {
        let (u, _, offset) = self.frame(p);
        let rho = offset.norm();
        if rho < 1e-12 || self.current == 0.0 { return Vec3::ZERO }
        let cos1 = (p - self.a).unit().dot(u);
        let cos2 = (p - self.b).unit().dot(u);
        u.cross(offset / rho) * (MU_0 * self.current / (4.0 * PI * rho) * (cos1 - cos2))
    }

    /// E at `p` (V/m) of the segment's uniform charge, Coulomb's law
    /// integrated in closed form: across the line kλ/ρ (z/r₁ + (L − z)/r₂),
    /// along it kλ (1/r₂ − 1/r₁), r₁ and r₂ the distances to the two ends.
    /// Zero on the line itself.
    pub fn electric(&self, p: Vec3) -> Vec3 {
        if self.charge == 0.0 { return Vec3::ZERO }
        let (u, z, offset) = self.frame(p);
        let rho = offset.norm();
        let l = self.length();
        let (r1, r2) = ((z * z + rho * rho).sqrt(), ((l - z) * (l - z) + rho * rho).sqrt());
        if r1 < 1e-12 || r2 < 1e-12 { return Vec3::ZERO }
        let k = COULOMB * self.charge;
        let along = u * (k * (1.0 / r2 - 1.0 / r1));
        if rho < 1e-12 { return along }
        along + offset / rho * (k / rho * (z / r1 + (l - z) / r2))
    }
}

/// The segments of a polyline (metres) carrying `current` (A) from its
/// first point to its last, with `charge` per length (C/m).
pub fn polyline(points: &[Vec3], current: f64, charge: f64) -> Vec<Segment> {
    points.windows(2).map(|w| Segment { a: w[0], b: w[1], current, charge }).collect()
}

/// B at `p` (T) of all the segments.
pub fn magnetic(segments: &[Segment], p: Vec3) -> Vec3 { segments.iter().map(|s| s.magnetic(p)).sum() }

/// E at `p` (V/m) of all the segments' charges.
pub fn electric(segments: &[Segment], p: Vec3) -> Vec3 { segments.iter().map(|s| s.electric(p)).sum() }

/// The Poynting vector S = E × B / μ₀ (W/m²): the energy's flow, its
/// power through a unit area facing it.
pub fn poynting(e: Vec3, b: Vec3) -> Vec3 { e.cross(b) / MU_0 }

/// The capacitance per length of two parallel round conductors (F/m),
/// radius `radius` and centres `separation` apart (metres), in vacuum or
/// air: πε₀ / arcosh(d / 2a), exact for long straight wires; ≈ πε₀/ln(d/a)
/// when d ≫ a.
pub fn two_wire_capacitance(separation: f64, radius: f64) -> f64 {
    PI * EPSILON_0 / (separation / (2.0 * radius)).acosh()
}

/// The capacitance per length of a coaxial line (F/m), inner radius `a`,
/// outer `b` (metres): 2πε₀ / ln(b/a).
pub fn coaxial_capacitance(a: f64, b: f64) -> f64 { 2.0 * PI * EPSILON_0 / (b / a).ln() }

/// A DC line of two parallel conductors, the model Feynman draws: a supply
/// at `from` feeding a load at `to` (metres), the outgoing conductor
/// offset by +`separation`/2 along `across` and the return by −, each of
/// `radius` (metres), `volts` between them and `amps` around the loop.
///
/// Assumptions: straight conductors in air, the voltage the same all along
/// (a resistive line's drop is a segment's own: `resistive`), each
/// conductor's charge a uniform line charge ±CV (the two-wire capacitance
/// per length), its current a filament at its centre; the ends' fields
/// (the supply and the load closing the loop) left out, so the fields are
/// a long line's away from its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoWireLine {
    pub from: Vec3,
    pub to: Vec3,
    pub across: Vec3,
    pub separation: f64,
    pub radius: f64,
    pub volts: f64,
    pub amps: f64,
}

impl TwoWireLine {
    /// The charge per length on the outgoing conductor (C/m); the return
    /// carries its negative.
    pub fn charge(&self) -> f64 { two_wire_capacitance(self.separation, self.radius) * self.volts }

    /// The two conductors as segments: outgoing (+charge, current from the
    /// supply) and return (−charge, current back).
    pub fn segments(&self) -> [Segment; 2] {
        let half = self.across.unit() * (self.separation / 2.0);
        let q = self.charge();
        [
            Segment { a: self.from + half, b: self.to + half, current: self.amps, charge: q },
            Segment { a: self.to - half, b: self.from - half, current: self.amps, charge: -q },
        ]
    }

    pub fn electric(&self, p: Vec3) -> Vec3 { electric(&self.segments(), p) }
    pub fn magnetic(&self, p: Vec3) -> Vec3 { magnetic(&self.segments(), p) }
    /// S at `p` (W/m²): along the line from supply to load between the
    /// wires.
    pub fn poynting(&self, p: Vec3) -> Vec3 { poynting(self.electric(p), self.magnetic(p)) }
    /// The power delivered (W): V × I.
    pub fn power(&self) -> f64 { self.volts * self.amps }
}

/// The fields at a resistive conductor's surface: a wire along `axis`
/// carrying `amps` (A) with `ohms_per_metre` of resistance and `radius`
/// (m) needs an axial E = I R′ inside it and at its surface (V/m) to drive
/// the current, and has B = μ₀I/(2πa) around it (T) there. Their S points
/// into the wire, I²R′/(2πa) W/m², the I²R the wire turns into heat
/// arriving from outside (Feynman II, 27-5).
pub fn resistive_surface(axis: Vec3, amps: f64, ohms_per_metre: f64, radius: f64, outward: Vec3) -> (Vec3, Vec3) {
    let u = axis.unit();
    let n = outward.across(u).unit();
    let e = u * (amps * ohms_per_metre);
    let b = u.cross(n) * (MU_0 * amps / (2.0 * PI * radius));
    (e, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calculus::{flux, path_integral};

    fn close(a: f64, b: f64, tol: f64) -> bool { (a - b).abs() <= tol * b.abs() }

    #[test]
    fn constants() {
        assert!(close(EPSILON_0, 8.854_187_8e-12, 1e-8));
        assert!(close(COULOMB, 8.987_551_8e9, 1e-8));
    }

    /// A long wire's B at 1 cm from 1 A: μ₀I/(2πr) = 20 µT, circling it
    /// right-handed; Ampère: its circulation μ₀I.
    #[test]
    fn long_wire() {
        let wire = Segment { a: Vec3::new(0.0, 0.0, -100.0), b: Vec3::new(0.0, 0.0, 100.0), current: 1.0, charge: 0.0 };
        let b = wire.magnetic(Vec3::new(0.01, 0.0, 0.0));
        assert!(close(b.y, 2e-5, 1e-6), "{b:?}");
        assert!(b.x.abs() < 1e-15 && b.z.abs() < 1e-15);
        let f = |p: Vec3| wire.magnetic(p);
        let circle: Vec<Vec3> = (0..=400).map(|k| { let t = 2.0 * PI * k as f64 / 400.0; Vec3::new(0.05 * t.cos(), 0.05 * t.sin(), 0.0) }).collect();
        assert!(close(path_integral(&f, &circle), MU_0, 1e-4));
    }

    /// A finite segment's B against Biot–Savart summed in small pieces.
    #[test]
    fn segment_against_summed_pieces() {
        let s = Segment { a: Vec3::new(0.0, 0.0, 0.0), b: Vec3::new(0.3, 0.1, 0.0), current: 2.0, charge: 1e-9 };
        let p = Vec3::new(0.05, 0.2, 0.07);
        let n = 20_000;
        let dl = (s.b - s.a) / n as f64;
        let (mut b, mut e) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..n {
            let at = s.a + dl * (k as f64 + 0.5);
            let r = p - at;
            b += dl.cross(r) * (MU_0 * s.current / (4.0 * PI * r.norm().powi(3)));
            e += r * (COULOMB * s.charge * dl.norm() / r.norm().powi(3));
        }
        assert!((s.magnetic(p) - b).norm() < 1e-6 * b.norm(), "{:?} {:?}", s.magnetic(p), b);
        assert!((s.electric(p) - e).norm() < 1e-6 * e.norm(), "{:?} {:?}", s.electric(p), e);
    }

    /// A long line charge's E: λ/(2πε₀ρ); Gauss: its flux through a
    /// cylinder around it, λL/ε₀.
    #[test]
    fn line_charge() {
        let s = Segment { a: Vec3::new(0.0, 0.0, -1000.0), b: Vec3::new(0.0, 0.0, 1000.0), current: 0.0, charge: 1e-9 };
        let e = s.electric(Vec3::new(0.02, 0.0, 0.0));
        assert!(close(e.x, 1e-9 / (2.0 * PI * EPSILON_0 * 0.02), 1e-6));
        let f = |p: Vec3| s.electric(p);
        let cylinder = |u: f64, v: f64| Vec3::new(0.02 * (2.0 * PI * u).cos(), 0.02 * (2.0 * PI * u).sin(), v - 0.5);
        assert!(close(flux(&f, cylinder, 400, 20), 1e-9 * 1.0 / EPSILON_0, 1e-3));
    }

    /// A coaxial DC line carries its power V × I in the field between its
    /// conductors: ∬ S · dA over the annulus a < r < b.
    #[test]
    fn coaxial_power_flows_in_the_field() {
        let (a, b, volts, amps) = (0.001, 0.004, 12.0, 0.5);
        let lambda = coaxial_capacitance(a, b) * volts;
        // The inner conductor, long against b; the outer shell's fields
        // vanish inside it.
        let inner = Segment { a: Vec3::new(0.0, 0.0, -50.0), b: Vec3::new(0.0, 0.0, 50.0), current: amps, charge: lambda };
        let s = |p: Vec3| poynting(inner.electric(p), inner.magnetic(p));
        // u radial a→b on a log scale (the integrand goes as 1/r), v around.
        let annulus = |u: f64, v: f64| { let r = a * (b / a).powf(u); Vec3::new(r * (2.0 * PI * v).cos(), r * (2.0 * PI * v).sin(), 0.0) };
        let p = flux(&s, annulus, 200, 200);
        assert!(close(p, volts * amps, 1e-3), "{p} W against {}", volts * amps);
    }

    /// The I²R a resistive wire heats with flows in through its surface:
    /// the inward flux of S over a length L is I²R′L.
    #[test]
    fn resistor_takes_its_power_from_outside() {
        let (amps, ohms_per_metre, radius, length) = (0.5, 4.0, 0.0005, 0.1);
        let s = |p: Vec3| { let (e, b) = resistive_surface(Vec3::Z, amps, ohms_per_metre, radius, p); poynting(e, b) };
        let surface = |u: f64, v: f64| Vec3::new(radius * (2.0 * PI * u).cos(), radius * (2.0 * PI * u).sin(), v * length);
        // r_u × r_v points outward: the inflow is its negative.
        let inflow = -flux(&s, surface, 200, 10);
        assert!(close(inflow, amps * amps * ohms_per_metre * length, 1e-3), "{inflow}");
    }

    /// The model line: between the wires S points from supply to load, and
    /// the whole plane across the line carries ≈ V × I (the ends' fields
    /// left out, so within a few per cent at the middle of a long line).
    #[test]
    fn two_wire_line() {
        let line = TwoWireLine { from: Vec3::new(-5.0, 0.0, 0.0), to: Vec3::new(5.0, 0.0, 0.0), across: Vec3::Y, separation: 0.02, radius: 0.0005, volts: 12.0, amps: 0.5 };
        let mid = line.poynting(Vec3::ZERO);
        assert!(mid.x > 0.0 && mid.y.abs() < 1e-9 * mid.x && mid.z.abs() < 1e-9 * mid.x, "{mid:?}");
        // The plane x = 0, outside the conductors: polar patches around
        // each wire out to half the separation, and the rest, by a disc
        // around the pair, less those patches (patches avoid the 1/r²
        // singularities a uniform mesh would sample badly).
        let s = |p: Vec3| line.poynting(p);
        let d = line.separation / 2.0;
        let around = |cy: f64| move |u: f64, v: f64| {
            let r = line.radius * (d / line.radius).powf(u);
            Vec3::new(0.0, cy + r * (2.0 * PI * v).cos(), r * (2.0 * PI * v).sin())
        };
        // r_u × r_v for (0, cos, sin) radial and the angle: +x.
        let near = flux(&s, around(d), 200, 200) + flux(&s, around(-d), 200, 200);
        // The rest of the plane: an annulus from 2d to 100d around the
        // centre (log-spaced), plus the region between the two patches
        // and that annulus.
        let far = |u: f64, v: f64| { let r = 2.0 * d * 50f64.powf(u); Vec3::new(0.0, r * (2.0 * PI * v).cos(), r * (2.0 * PI * v).sin()) };
        let outer = flux(&s, far, 200, 400);
        // Between: the disc of radius 2d less the two patches, sampled on
        // a fine grid with the patches masked out.
        let n = 800;
        let h = 4.0 * d / n as f64;
        let mut between = 0.0;
        for i in 0..n {
            for j in 0..n {
                let (y, z) = (-2.0 * d + (i as f64 + 0.5) * h, -2.0 * d + (j as f64 + 0.5) * h);
                if y * y + z * z > 4.0 * d * d { continue }
                if ((y - d).powi(2) + z * z).sqrt() < d || ((y + d).powi(2) + z * z).sqrt() < d { continue }
                between += s(Vec3::new(0.0, y, z)).x * h * h;
            }
        }
        let total = near + outer + between;
        assert!(close(total, line.power(), 0.03), "{total} W against {} (near {near}, between {between}, outer {outer})", line.power());
    }
}

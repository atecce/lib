//! Lagrangian and Hamiltonian mechanics, after W. R. Hamilton, "On a
//! General Method in Dynamics", Phil. Trans. R. Soc. Lond. 124 (1834),
//! 247–308, and "Second Essay on a General Method in Dynamics", Phil.
//! Trans. 125 (1835), 95–144: the principle of stationary action, his
//! characteristic and principal functions V and S, and his canonical
//! equations (A.) of 1835.
//!
//! Three layers, kept apart:
//!
//! 1. **His**, the canon: his printed lines, with page and his numbering,
//!    in data/hamilton_1834.tsv and data/hamilton_1835.tsv (the tests'
//!    `canon` module reads them). His letters: η the marks of position
//!    (coordinates), ϖ = δT/δη′ (12.) of 1835 (today's momenta), T half the
//!    living force (4.), U the force-function (2.) of 1834 (today's
//!    potential energy with its sign reversed), H = F − U (17.) of 1835
//!    (today's energy; T = U + H, (6.) of 1834), S = ∫₀ᵗ(T + U)dt the
//!    principal function ((V⁷.) of 1834; today's action, the Lagrangian
//!    being T + U = T − potential), V = ∫₀ᵗ2T dt the characteristic
//!    function ((B.) of 1834). The functions below carry his names and
//!    labels.
//! 2. **The systems**: a mass on a spring, a pendulum, a projectile in a
//!    uniform field, and Kepler's problem (a body about a fixed centre of
//!    inverse-square attraction), each given by the coefficients of its T
//!    (½ Σ cᵢ η′ᵢ², the masses or a moment of inertia) and its force-
//!    function U, in SI units (kg, m, s, J). Hamilton's U for Kepler's
//!    problem is his (2.) with f(r) = 1/r times the constant of
//!    attraction.
//! 3. **Ours** (the tests' `ours` module): the motion by `math::variation`
//!    (the path that makes S stationary between fixed ends) and by
//!    `math::ode` (his canonical equations stepped by Störmer–Verlet or
//!    RK4), checked against each other and against his relations: that
//!    the true path makes S stationary (a perturbation changes S at second
//!    order, not first), that (A.) reproduce Lagrange's (3.), that S's
//!    partial coefficients are his (X⁷.)–(Z⁷.), and Noether's
//!    correspondence: a Lagrangian unchanged by a shift in time conserves
//!    H, one unchanged by rotation (Kepler's) conserves the angular
//!    momentum, one unchanged by a translation (the projectile's, across
//!    the field) its momentum along it; and where the symmetry is broken,
//!    the quantity is not conserved. The theorem is E. Noether's,
//!    "Invariante Variationsprobleme", Nachrichten von der Gesellschaft der
//!    Wissenschaften zu Göttingen, Math.-phys. Klasse (1918) 235–257 (cited
//!    as its source, not transcribed). For a textbook account of the
//!    principle, R. P. Feynman, The Feynman Lectures on Physics, vol. II,
//!    ch. 19, "The Principle of Least Action" (cited only).

use math::ode::{rk4_step, verlet_step};
use math::variation::{action, stationary, Path};

/// A system of the kind Hamilton treats: T = ½ Σ cᵢ η′ᵢ², the cᵢ
/// constant (masses, or a moment of inertia), and a force-function U(η)
/// of position only; so F = Σ ϖᵢ²/2cᵢ and H = F − U is separable. The
/// provided methods are his quantities, each with his label.
pub trait System {
    /// The cᵢ of T = ½ Σ cᵢ η′ᵢ².
    fn coefficients(&self) -> Vec<f64>;
    /// U(η), his force-function ((1.), (2.) of 1834): the forces are its
    /// partial coefficients, mᵢx″ᵢ = δU/δxᵢ (3.).
    fn force_function(&self, eta: &[f64]) -> f64;
    /// δU/δηᵢ, the generalized forces.
    fn force(&self, eta: &[f64]) -> Vec<f64>;

    /// T, half the living force ((4.) of 1834 and 1835).
    fn kinetic(&self, eta_dot: &[f64]) -> f64 {
        0.5 * self.coefficients().iter().zip(eta_dot).map(|(c, v)| c * v * v).sum::<f64>()
    }

    /// T + U, the integrand of his S ((V⁷.) of 1834): today's Lagrangian.
    fn lagrangian(&self, _t: f64, eta: &[f64], eta_dot: &[f64]) -> f64 {
        self.kinetic(eta_dot) + self.force_function(eta)
    }

    /// ϖᵢ = δT/δη′ᵢ ((12.) of 1835).
    fn momenta(&self, eta_dot: &[f64]) -> Vec<f64> {
        self.coefficients().iter().zip(eta_dot).map(|(c, v)| c * v).collect()
    }

    /// η′ᵢ = δF/δϖᵢ ((14.) of 1835).
    fn velocities(&self, pomega: &[f64]) -> Vec<f64> {
        self.coefficients().iter().zip(pomega).map(|(c, p)| p / c).collect()
    }

    /// H = F − U ((17.) of 1835), F being T in the ϖ ((13.)).
    fn hamiltonian(&self, eta: &[f64], pomega: &[f64]) -> f64 {
        let f: f64 = self.coefficients().iter().zip(pomega).map(|(c, p)| p * p / (2.0 * c)).sum();
        f - self.force_function(eta)
    }
}

/// The step of the central differences [`canonical`] takes of H.
pub const DH: f64 = 1e-6;

/// His canonical equations (A.) of 1835, p. 98, as he wrote them, from H
/// alone: dηᵢ/dt = δH/δϖᵢ, dϖᵢ/dt = −δH/δηᵢ, the partial coefficients
/// taken by central differences of [`System::hamiltonian`] (step [`DH`]).
/// Returns (dη/dt, dϖ/dt).
pub fn canonical(sys: &impl System, eta: &[f64], pomega: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let partial = |of_pomega: bool, i: usize| {
        let (mut a, mut b) = (eta.to_vec(), pomega.to_vec());
        let x = if of_pomega { &mut b } else { &mut a };
        let h = DH * x[i].abs().max(1.0);
        x[i] += h;
        let up = sys.hamiltonian(&a, &b);
        let (mut a, mut b) = (eta.to_vec(), pomega.to_vec());
        let x = if of_pomega { &mut b } else { &mut a };
        x[i] -= h;
        (up - sys.hamiltonian(&a, &b)) / (2.0 * h)
    };
    let n = eta.len();
    ((0..n).map(|i| partial(true, i)).collect(), (0..n).map(|i| -partial(false, i)).collect())
}

/// Lagrange's equations in his form, (3.) of 1835, p. 97: d/dt δT/δη′ᵢ −
/// δT/δηᵢ = δU/δηᵢ (here δT/δηᵢ = 0, the cᵢ being constant). Returns the
/// left side less the right for given η, η″: cᵢη″ᵢ − δU/δηᵢ.
pub fn lagrange_residual(sys: &impl System, eta: &[f64], eta_ddot: &[f64]) -> Vec<f64> {
    let f = sys.force(eta);
    sys.coefficients().iter().zip(eta_ddot).zip(f).map(|((c, a), g)| c * a - g).collect()
}

/// His principal function S = ∫₀ᵗ(T + U)dt ((V⁷.) of 1834), along a path,
/// by `math::variation::action` (the midpoint rule).
pub fn principal_function(sys: &impl System, path: &Path) -> f64 {
    action(&|t, q: &[f64], v: &[f64]| sys.lagrangian(t, q, v), path)
}

/// His characteristic function V = ∫₀ᵗ2T dt ((B.) of 1834), the action
/// of the older law of least action, along a path (the midpoint rule).
pub fn characteristic_function(sys: &impl System, path: &Path) -> f64 {
    action(&|_, _: &[f64], v: &[f64]| 2.0 * sys.kinetic(v), path)
}

/// The path from `a` at time 0 to `b` at time `t` that makes S
/// stationary (his remark on S, 1835 p. 99: "the conditions for its
/// variation vanishing … are precisely the differential equations of
/// motion"), by `math::variation::stationary` on `n` segments from the
/// straight line. None if Newton fails.
pub fn stationary_path(sys: &impl System, a: &[f64], b: &[f64], t: f64, n: usize) -> Option<Path> {
    let l = |t: f64, q: &[f64], v: &[f64]| sys.lagrangian(t, q, v);
    stationary(&l, Path::line(0.0, t, a, b, n), 1e-9, 50).map(|s| s.path)
}

/// The motion from (η, ϖ) by his (A.), `steps` steps of `h`, by
/// Störmer–Verlet (`math::ode::verlet_step`, with δF/δϖ = ϖ/c and
/// −δU/δη). Returns every state, the first included.
pub fn motion(sys: &impl System, eta: &[f64], pomega: &[f64], h: f64, steps: usize) -> Vec<(Vec<f64>, Vec<f64>)> {
    let dt_dp = |p: &[f64]| sys.velocities(p);
    let dv_dq = |q: &[f64]| sys.force(q).into_iter().map(|g| -g).collect::<Vec<_>>();
    let (mut q, mut p) = (eta.to_vec(), pomega.to_vec());
    let mut out = vec![(q.clone(), p.clone())];
    for _ in 0..steps {
        verlet_step(&dt_dp, &dv_dq, &mut q, &mut p, h);
        out.push((q.clone(), p.clone()));
    }
    out
}

/// The motion from (η, ϖ) by his (A.) exactly as [`canonical`] takes
/// them from H, stepped by RK4 (`math::ode::rk4_step`).
pub fn motion_rk4(sys: &impl System, eta: &[f64], pomega: &[f64], h: f64, steps: usize) -> Vec<(Vec<f64>, Vec<f64>)> {
    let n = eta.len();
    let f = |_: f64, y: &[f64]| {
        let (a, b) = canonical(sys, &y[..n], &y[n..]);
        a.into_iter().chain(b).collect::<Vec<_>>()
    };
    let mut y: Vec<f64> = eta.iter().chain(pomega).copied().collect();
    let mut out = vec![(eta.to_vec(), pomega.to_vec())];
    for i in 0..steps {
        y = rk4_step(&f, i as f64 * h, &y, h);
        out.push((y[..n].to_vec(), y[n..].to_vec()));
    }
    out
}

/// Noether's charge of a symmetry, Σ ϖᵢ ξᵢ(η), ξ the symmetry's generator
/// (the direction δη = εξ(η) in which the Lagrangian is unchanged).
pub fn noether_charge(eta: &[f64], pomega: &[f64], xi: impl Fn(&[f64]) -> Vec<f64>) -> f64 {
    pomega.iter().zip(xi(eta)).map(|(p, x)| p * x).sum()
}

/// A mass on a spring: η = [x] (m), T = ½ m x′², U = −½ k x² (J).
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    /// kg.
    pub mass: f64,
    /// N/m.
    pub stiffness: f64,
}

impl System for Spring {
    fn coefficients(&self) -> Vec<f64> { vec![self.mass] }
    fn force_function(&self, eta: &[f64]) -> f64 { -0.5 * self.stiffness * eta[0] * eta[0] }
    fn force(&self, eta: &[f64]) -> Vec<f64> { vec![-self.stiffness * eta[0]] }
}

/// A simple pendulum: η = [θ], the angle (rad) from the downward
/// vertical; T = ½ m l² θ′², U = m g l cos θ.
#[derive(Clone, Copy, Debug)]
pub struct Pendulum {
    /// kg.
    pub mass: f64,
    /// m.
    pub length: f64,
    /// m/s².
    pub gravity: f64,
}

impl System for Pendulum {
    fn coefficients(&self) -> Vec<f64> { vec![self.mass * self.length * self.length] }
    fn force_function(&self, eta: &[f64]) -> f64 { self.mass * self.gravity * self.length * eta[0].cos() }
    fn force(&self, eta: &[f64]) -> Vec<f64> { vec![-self.mass * self.gravity * self.length * eta[0].sin()] }
}

/// A projectile in a uniform field: η = [x, y] (m), y upward; T = ½ m (x′²
/// + y′²), U = −m g y.
#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    /// kg.
    pub mass: f64,
    /// m/s².
    pub gravity: f64,
}

impl System for Projectile {
    fn coefficients(&self) -> Vec<f64> { vec![self.mass, self.mass] }
    fn force_function(&self, eta: &[f64]) -> f64 { -self.mass * self.gravity * eta[1] }
    fn force(&self, _: &[f64]) -> Vec<f64> { vec![0.0, -self.mass * self.gravity] }
}

/// Kepler's problem: a body about a fixed centre at the origin, η = [x, y]
/// (m) in the plane of its orbit; T = ½ m (x′² + y′²), U = m μ / r, μ the
/// centre's constant of attraction (G M, m³/s²): Hamilton's (2.) with f(r)
/// = μ/r, f′ negative, attraction.
#[derive(Clone, Copy, Debug)]
pub struct Kepler {
    /// kg.
    pub mass: f64,
    /// m³/s².
    pub mu: f64,
}

impl System for Kepler {
    fn coefficients(&self) -> Vec<f64> { vec![self.mass, self.mass] }
    fn force_function(&self, eta: &[f64]) -> f64 { self.mass * self.mu / eta[0].hypot(eta[1]) }
    fn force(&self, eta: &[f64]) -> Vec<f64> {
        let r = eta[0].hypot(eta[1]);
        let s = -self.mass * self.mu / (r * r * r);
        vec![s * eta[0], s * eta[1]]
    }
}

/// The papers as printed: every line the two tables transcribe, checked
/// against its quote and its page, his sets counted, his names and the
/// one reading noted.
#[cfg(test)]
mod canon {
    use std::collections::HashMap;

    const Y1834: &str = include_str!("../data/hamilton_1834.tsv");
    const Y1835: &str = include_str!("../data/hamilton_1835.tsv");
    const DOCUMENTS: &str = include_str!("../data/documents.tsv");

    struct Line { value: String, page: u32, quote: String, note: String }

    fn lines(table: &str, document: &str) -> HashMap<(String, String), Line> {
        let rows: Vec<_> = table.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "{l}");
            assert_eq!(f[3], document);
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

    fn at<'a>(t: &'a HashMap<(String, String), Line>, s: &str, f: &str) -> &'a Line { &t[&(s.to_string(), f.to_string())] }

    #[test]
    fn every_line_is_in_its_quote() {
        for (table, doc, pages, n) in [(Y1834, "hamilton-1834", 247..=308, 35), (Y1835, "hamilton-1835", 95..=144, 36)] {
            assert!(DOCUMENTS.lines().any(|l| l.starts_with(&format!("{doc}\t"))), "{doc} archived");
            let t = lines(table, doc);
            assert_eq!(t.len(), n, "{doc}");
            for ((s, f), l) in &t {
                assert!(l.quote.contains(&l.value), "{doc} {s} {f}: {} not in {}", l.value, l.quote);
                assert!(pages.contains(&l.page), "{doc} {s} {f}: p. {}", l.page);
            }
        }
    }

    /// 1834: the law of varying action (A.), its integral V (B.), the
    /// three sets (C.), (D.) (one row for each of x, y, z, a, b, c) and
    /// (E.), named on p. 252; and S at the close, V = tH + S (U⁷.).
    #[test]
    fn the_first_essay() {
        let t = lines(Y1834, "hamilton-1834");
        assert_eq!(at(&t, "A", "1").value, "δV=Σ.m(x′δx+y′δy+z′δz)−Σ.m(a′δa+b′δb+c′δc)+tδH,");
        assert_eq!(at(&t, "B", "1").value, "V=∫Σ.m(x′dx+y′dy+z′dz)=∫₀ᵗ2Tdt,");
        for s in ["C", "D", "3"] {
            assert_eq!(t.keys().filter(|(a, _)| a == s).count(), 3, "({s}.)");
        }
        assert_eq!(at(&t, "E", "1").value, "δV/δH=t:");
        assert_eq!(at(&t, "name", "V").value, "CHARACTERISTIC FUNCTION");
        assert_eq!(at(&t, "name", "A").value, "LAW OF VARYING ACTION");
        assert!(at(&t, "name", "stationary").quote.contains("law of least, or as it might be better called, of stationary action"));
        assert_eq!(at(&t, "U7", "1").value, "V=tH+S,");
        assert_eq!(at(&t, "V7", "1").value, "S=∫₀ᵗ(T+U)dt,");
        assert_eq!(at(&t, "6", "1").value, "T=U+H.");
        assert_eq!(at(&t, "X7", "1").value, "δS/δt=−H;");
        assert_eq!(t.values().filter(|l| l.page == 307).count(), 8);
    }

    /// (W⁷.) prints −Hdt where (X⁷.) takes δt: the note says so, and the
    /// value stays as printed. No other line carries a note but the
    /// limits of (27.) of 1835.
    #[test]
    fn readings_noted_not_corrected() {
        let t = lines(Y1834, "hamilton-1834");
        let w = at(&t, "W7", "1");
        assert!(w.value.starts_with("δS=−Hdt+"));
        assert!(w.note.contains("read −Hδt"));
        assert_eq!(t.values().filter(|l| !l.note.is_empty()).count(), 1);
        let u = lines(Y1835, "hamilton-1835");
        assert_eq!(u.values().filter(|l| !l.note.is_empty()).count(), 1);
        assert!(!at(&u, "27", "1").note.is_empty());
    }

    /// 1835: his η and ϖ, H = F − U (17.), the canonical equations (A.),
    /// "6n ordinary differential equations of the first order", the
    /// integrals (B.) by one function S, named the principal function on
    /// p. 99, and its pair of partial differential equations (C.).
    #[test]
    fn the_second_essay() {
        let t = lines(Y1835, "hamilton-1835");
        assert_eq!(at(&t, "12", "1").value, "δT/δη′₁=ϖ₁, ...δT/δη′₃ₙ=ϖ₃ₙ,");
        assert!(at(&t, "17", "1").value.starts_with("H=F−U="));
        assert_eq!(at(&t, "A", "1").value, "dη₁/dt=δH/δϖ₁; dϖ₁/dt=−δH/δη₁;");
        for s in ["A", "B"] {
            let rows: Vec<_> = t.keys().filter(|(a, _)| a == s).map(|(_, f)| f.as_str()).collect();
            assert_eq!(rows.len(), 3, "({s}.)");
            assert!(rows.contains(&"3n"));
        }
        assert_eq!(at(&t, "count", "A").value, "6n ordinary differential equations of the first order");
        assert_eq!(at(&t, "B", "1").value, "ϖ₁=δS/δη₁; p₁=−δS/δe₁;");
        assert_eq!(at(&t, "name", "S").value, "PRINCIPAL FUNCTION");
        assert_eq!(at(&t, "first", "S").value, "S=∫₀ᵗ(T+U)dt,");
        assert_eq!(at(&t, "30", "1").value, "δS/δt=S′−Σ.ϖ(δH/δϖ)=−H.");
        assert_eq!(at(&t, "31", "1").value, "dH/dt=Σ((δH/δη)(dη/dt)+(δH/δϖ)(dϖ/dt))=0.");
        assert_eq!(t.keys().filter(|(a, _)| a == "C").count(), 2);
        // The first essay's S is the second's: the same integral.
        let first = lines(Y1834, "hamilton-1834");
        assert_eq!(at(&first, "V7", "1").value, at(&t, "first", "S").value);
    }
}

/// Ours: the motion of the four systems by `math::variation` and
/// `math::ode`, checked against Hamilton's relations, each keyed to his
/// label, and Noether's correspondence.
#[cfg(test)]
mod ours {
    use super::*;
    use std::f64::consts::PI;

    const SPRING: Spring = Spring { mass: 2.0, stiffness: 8.0 }; // ω = 2 rad/s
    const PENDULUM: Pendulum = Pendulum { mass: 1.0, length: 1.0, gravity: 9.81 };
    const PROJECTILE: Projectile = Projectile { mass: 0.5, gravity: 9.81 };
    const KEPLER: Kepler = Kepler { mass: 1.0, mu: 1.0 };

    /// The spring's true path between x = 1 at 0 and x = cos 2 at t = 1
    /// is x = cos 2t (ω = 2, the time 1 s under half a period, π/2, so S
    /// is a true minimum). The search finds it: from the straight line,
    /// the stationary path of S on 400 segments is cos 2t to 10⁻⁵ (the
    /// midpoint rule's O(h²)). Perturbed by ε sin(πt), S changes by c₂ε²:
    /// at ε and ε/2 the changes stand as 4 to 1 (second order); about a
    /// path that is not the true one (the straight line), as 2 to 1 (first
    /// order). And the change about the true path is the second
    /// variation's, ½ε² ∫ (m η̇² − k η²) dt, in closed form.
    #[test]
    fn the_true_path_makes_s_stationary() {
        let n = 400;
        let truth = stationary_path(&SPRING, &[1.0], &[2f64.cos()], 1.0, n).unwrap();
        for (k, x) in truth.q.iter().enumerate() {
            assert!((x[0] - (2.0 * truth.time(k)).cos()).abs() < 1e-5, "node {k}");
        }
        let line = Path::line(0.0, 1.0, &[1.0], &[2f64.cos()], n);
        let perturbed = |p: &Path, e: f64| {
            let mut q = p.clone();
            for (k, x) in q.q.iter_mut().enumerate() { x[0] += e * (PI * k as f64 / n as f64).sin() }
            q
        };
        let change = |p: &Path, e: f64| principal_function(&SPRING, &perturbed(p, e)) - principal_function(&SPRING, p);
        let e = 1e-2;
        let true_ratio = change(&truth, e) / change(&truth, e / 2.0);
        let line_ratio = change(&line, e) / change(&line, e / 2.0);
        // ½ε² ∫₀¹ (m π² cos² πt − k sin² πt) dt = ¼ε² (m π² − k).
        let second = 0.25 * e * e * (SPRING.mass * PI * PI - SPRING.stiffness);
        eprintln!("stationarity: true ratio {true_ratio}, line ratio {line_ratio}; ΔS {:e} against ¼ε²(mπ² − k) {second:e}", change(&truth, e));
        assert!((true_ratio - 4.0).abs() < 1e-6, "{true_ratio}");
        assert!((line_ratio - 2.0).abs() < 0.05, "{line_ratio}");
        assert!((change(&truth, e) / second - 1.0).abs() < 1e-4);
    }

    /// (A.) of 1835 reproduce Lagrange's motion (3.): the pendulum's path
    /// between θ = 0.3 at 0 and θ = −0.5 at 1 s, found by making S
    /// stationary, gives the initial ϖ by his (B.), p = −δS/δe, here the
    /// discrete S's own coefficient at the first node (c θ′ − (h/2) δU/δθ
    /// on the first segment); his canonical equations, taken from H by
    /// central differences and stepped by RK4 from (0.3, p), pass through
    /// the path's nodes, the gap falling as h² (a quarter at twice the
    /// segments, under 10⁻⁵ rad at 400). Along the way (3.) holds for the
    /// stepped motion.
    #[test]
    fn canonical_equations_reproduce_lagrange() {
        let (a, b, t) = (0.3, -0.5, 1.0);
        let gap = |n: usize| {
            let path = stationary_path(&PENDULUM, &[a], &[b], t, n).expect("a stationary path");
            let h = path.step();
            let (q0, q1) = (path.q[0][0], path.q[1][0]);
            let p0 = PENDULUM.momenta(&[(q1 - q0) / h])[0] - 0.5 * h * PENDULUM.force(&[0.5 * (q0 + q1)])[0];
            let run = motion_rk4(&PENDULUM, &[a], &[p0], h, n);
            let worst = run.iter().zip(&path.q).map(|((q, _), x)| (q[0] - x[0]).abs()).fold(0.0, f64::max);
            (worst, run, h)
        };
        let (coarse, _, _) = gap(200);
        let (worst, run, h) = gap(400);
        eprintln!("canonical against Lagrange: largest gap {coarse:e} rad at 200 segments, {worst:e} at 400");
        assert!(worst < 1e-5, "{worst}");
        assert!((coarse / worst - 4.0).abs() < 0.2, "{coarse} {worst}");
        // (3.) along the stepped motion: c θ″ − δU/δθ, θ″ by differences.
        for k in [50, 200, 350] {
            let acc = (run[k + 1].0[0] - 2.0 * run[k].0[0] + run[k - 1].0[0]) / (h * h);
            let r = lagrange_residual(&PENDULUM, &run[k].0, &[acc]);
            assert!(r[0].abs() < 1e-3, "(3.) at {k}: {}", r[0]);
        }
        // (A.) as he wrote them, by differences of H, against the exact
        // δH/δϖ = ϖ/c and −δH/δη = δU/δη.
        let (dq, dp) = canonical(&PENDULUM, &[0.4], &[1.3]);
        assert!((dq[0] - 1.3).abs() < 1e-8 && (dp[0] - PENDULUM.force(&[0.4])[0]).abs() < 1e-8);
    }

    /// S's partial coefficients, (X⁷.), (Y⁷.), (Z⁷.) of 1834 (and (B.),
    /// (30.) of 1835): for the projectile, varying the end of the
    /// stationary path changes S by m x′ δx (the final momentum), varying
    /// the start by −m a′ δa, and lengthening the time by −H δt. Each by
    /// re-solving the stationary path and differencing S, against the
    /// motion's own momenta and H, to 10⁻⁶ relative. On the true
    /// (parabolic) path the midpoint rule's S exceeds S by m g² h³/24 a
    /// segment (it undercounts ∫T by m g² h³/24 and overcounts ∫U by m g²
    /// h³/12), a total m g² t³/24n² that depends on t but not on the ends:
    /// so (Y⁷.), (Z⁷.) come out exact and (X⁷.) off by m g² t²/8n²
    /// (3.76 × 10⁻³ at 60 segments, as found), which the estimates at 60
    /// and 120 segments, combined as (4S₁₂₀′ − S₆₀′)/3, remove. And (U⁷.): V =
    /// tH + S along the true path, V = ∫2T dt (B.).
    #[test]
    fn the_principal_function_s_coefficients() {
        let sys = PROJECTILE;
        let (a, b, t, n) = ([0.0, 0.0], [10.0, 2.0], 1.5, 60);
        let s_n = |a: &[f64], b: &[f64], t: f64, n: usize| principal_function(&sys, &stationary_path(&sys, a, b, t, n).unwrap());
        let s = |a: &[f64], b: &[f64], t: f64| s_n(a, b, t, n);
        // The true motion: x = 10t/1.5, y = v₀t − ½gt², y(1.5) = 2.
        let (vx, vy0) = (10.0 / t, (2.0 + 0.5 * sys.gravity * t * t) / t);
        let (vy1, m) = (vy0 - sys.gravity * t, sys.mass);
        let d = 1e-3;
        let dx = (s(&a, &[b[0] + d, b[1]], t) - s(&a, &[b[0] - d, b[1]], t)) / (2.0 * d);
        let dy = (s(&a, &[b[0], b[1] + d], t) - s(&a, &[b[0], b[1] - d], t)) / (2.0 * d);
        let da = (s(&[a[0] + d, a[1]], &b, t) - s(&[a[0] - d, a[1]], &b, t)) / (2.0 * d);
        let db = (s(&[a[0], a[1] + d], &b, t) - s(&[a[0], a[1] - d], &b, t)) / (2.0 * d);
        let dt_n = |n: usize| (s_n(&a, &b, t + d, n) - s_n(&a, &b, t - d, n)) / (2.0 * d);
        let (dt60, dt120) = (dt_n(60), dt_n(120));
        let dt = (4.0 * dt120 - dt60) / 3.0;
        let h = sys.hamiltonian(&a, &sys.momenta(&[vx, vy0]));
        let close = |x: f64, y: f64| (x - y).abs() < 1e-6 * y.abs().max(1.0);
        eprintln!("(Y⁷.) {dx} {dy} against {} {}; (Z⁷.) {da} {db} against {} {}; (X⁷.) {dt60} {dt120} → {dt} against {}", m * vx, m * vy1, -m * vx, -m * vy0, -h);
        assert!(close(dx, m * vx) && close(dy, m * vy1), "(Y⁷.)");
        assert!(close(da, -m * vx) && close(db, -m * vy0), "(Z⁷.)");
        let bias = m * sys.gravity * sys.gravity * t * t / (8.0 * 60.0 * 60.0); // d/dt of m g² t³/24n²
        assert!((dt60 - (-h + bias)).abs() < 1e-6 * h.abs(), "(X⁷.) at 60: {dt60}, −H + bias {}", -h + bias);
        assert!(close(dt, -h), "(X⁷.)");
        // (U⁷.) V = tH + S, exactly in the continuum (V − S = ∫(T − U)dt
        // and T − U = H, (6.)); the midpoint rule's V − S falls short of
        // tH by its ∫(T − U) error, m g² t h²/8, and by nothing else (to
        // 10⁻⁹).
        let path = stationary_path(&sys, &a, &b, t, n).unwrap();
        let (v, s0) = (characteristic_function(&sys, &path), principal_function(&sys, &path));
        let short = m * sys.gravity * sys.gravity * t * path.step() * path.step() / 8.0;
        eprintln!("(U⁷.) V {v}, tH + S {}, short by {short}", t * h + s0);
        assert!((t * h + s0 - v - short).abs() < 1e-9 * v.abs(), "V {v}, tH + S {}", t * h + s0);
    }

    /// Noether, time: each system's Lagrangian has no t, so H is
    /// conserved ((31.) of 1835, dH/dt = 0). Stepped by Verlet, H's
    /// relative error stays bounded at O(h²) over a long run, the same in
    /// the last tenth as overall; with a Lagrangian that does depend on t
    /// (the spring's stiffness k(1 + ½ sin t)), H is not conserved: it
    /// moves by tens of percent.
    #[test]
    fn noether_time_conserves_h() {
        let check = |name: &str, sys: &dyn Fn() -> (f64, f64)| {
            let (early, late) = sys();
            eprintln!("H conserved, {name}: max |ΔH/H| {early:e} over the first tenth, {late:e} over all");
            // Bounded: no growth past the first tenth, or rounding only (the
            // projectile's, Verlet being exact for a constant force).
            assert!(late < 1e-3 && (late < 1.5 * early || late < 1e-9), "{name}: {early} {late}");
        };
        fn run(sys: &impl System, q: &[f64], p: &[f64], h: f64, steps: usize) -> (f64, f64) {
            let e0 = sys.hamiltonian(q, p);
            let m = motion(sys, q, p, h, steps);
            let err = |s: &[(Vec<f64>, Vec<f64>)]| s.iter().map(|(q, p)| ((sys.hamiltonian(q, p) - e0) / e0).abs()).fold(0.0, f64::max);
            (err(&m[..steps / 10]), err(&m))
        }
        check("spring", &|| run(&SPRING, &[1.0], &[0.0], 1e-2, 100_000));
        check("pendulum", &|| run(&PENDULUM, &[1.0], &[0.0], 1e-3, 100_000));
        check("projectile", &|| run(&PROJECTILE, &[0.0, 0.0], &[2.0, 3.0], 1e-3, 10_000));
        check("kepler", &|| run(&KEPLER, &[0.5, 0.0], &[0.0, 3f64.sqrt()], 1e-3, 100_000));
        // Broken: k(t) = k(1 + ½ sin t), by RK4 on the explicit system.
        let k = |t: f64| SPRING.stiffness * (1.0 + 0.5 * t.sin());
        let f = |t: f64, y: &[f64]| vec![y[1] / SPRING.mass, -k(t) * y[0]];
        let energy = |t: f64, y: &[f64]| y[1] * y[1] / (2.0 * SPRING.mass) + 0.5 * k(t) * y[0] * y[0];
        let mut y = vec![1.0, 0.0];
        let e0 = energy(0.0, &y);
        let mut spread: f64 = 0.0;
        for i in 0..20_000 {
            y = rk4_step(&f, i as f64 * 1e-3, &y, 1e-3);
            spread = spread.max(((energy((i + 1) as f64 * 1e-3, &y) - e0) / e0).abs());
        }
        eprintln!("H with k(t): max |ΔH/H| {spread}");
        assert!(spread > 0.1, "{spread}");
    }

    /// Noether, rotation: Kepler's T + U is unchanged by a rotation of the
    /// plane (δη = ε(−y, x)), so its charge Σ ϖ ξ = x ϖ_y − y ϖ_x, the
    /// angular momentum, is conserved: Verlet keeps it to rounding over
    /// 100 orbits (it conserves it exactly, the force being central). With
    /// an anisotropic part added to the force-function, U = 1/r − 0.05(2x²
    /// + y²), rotation is broken, and it swings by tens of percent.
    #[test]
    fn noether_rotation_conserves_angular_momentum() {
        let rotation = |q: &[f64]| vec![-q[1], q[0]];
        // The symmetry itself: L(η + εξ, η′ + εξ′) − L = O(ε²).
        let (q, v) = ([0.7, -0.2], [0.3, 1.1]);
        let shifted = |e: f64| {
            let (c, s) = (e.cos(), e.sin());
            let r = |x: [f64; 2]| [c * x[0] - s * x[1], s * x[0] + c * x[1]];
            KEPLER.lagrangian(0.0, &r(q), &r(v)) - KEPLER.lagrangian(0.0, &q, &v)
        };
        assert!(shifted(1e-3).abs() < 1e-14 && shifted(0.5).abs() < 1e-14);
        let charge = |m: &[(Vec<f64>, Vec<f64>)]| m.iter().map(|(q, p)| noether_charge(q, p, rotation)).collect::<Vec<_>>();
        let m = motion(&KEPLER, &[0.5, 0.0], &[0.0, 3f64.sqrt()], 2.0 * PI / 1000.0, 100_000);
        let l = charge(&m);
        let drift = l.iter().map(|x| (x - l[0]).abs()).fold(0.0, f64::max) / l[0];
        eprintln!("angular momentum: {} , max relative drift {drift:e} over 100 orbits", l[0]);
        assert!(drift < 1e-12, "{drift}");
        // Broken: a force-function with a quadrupole part.
        struct Lopsided;
        impl System for Lopsided {
            fn coefficients(&self) -> Vec<f64> { vec![1.0, 1.0] }
            fn force_function(&self, q: &[f64]) -> f64 { 1.0 / q[0].hypot(q[1]) - 0.05 * (2.0 * q[0] * q[0] + q[1] * q[1]) }
            fn force(&self, q: &[f64]) -> Vec<f64> {
                let r3 = q[0].hypot(q[1]).powi(3);
                vec![-q[0] / r3 - 0.2 * q[0], -q[1] / r3 - 0.1 * q[1]]
            }
        }
        let m = motion(&Lopsided, &[0.5, 0.0], &[0.0, 3f64.sqrt()], 2.0 * PI / 1000.0, 20_000);
        let l: Vec<f64> = m.iter().map(|(q, p)| noether_charge(q, p, rotation)).collect();
        let swing = l.iter().map(|x| (x - l[0]).abs()).fold(0.0, f64::max) / l[0];
        eprintln!("angular momentum, rotation broken: swing {swing}");
        assert!(swing > 0.05, "{swing}");
    }

    /// Noether, translation: the projectile's T + U is unchanged by a
    /// shift across the field (δη = ε(1, 0)), so ϖ_x is conserved,
    /// exactly; along the field (δη = ε(0, 1)) U changes, and ϖ_y falls as
    /// −m g t.
    #[test]
    fn noether_translation_conserves_momentum_across_the_field() {
        let m = motion(&PROJECTILE, &[0.0, 0.0], &[2.0, 3.0], 1e-3, 1000);
        let across: Vec<f64> = m.iter().map(|(q, p)| noether_charge(q, p, |_| vec![1.0, 0.0])).collect();
        assert!(across.iter().all(|&x| x == 2.0));
        let along = noether_charge(&m[1000].0, &m[1000].1, |_| vec![0.0, 1.0]);
        assert!((along - (3.0 - PROJECTILE.mass * PROJECTILE.gravity * 1.0)).abs() < 1e-12, "{along}");
    }
}

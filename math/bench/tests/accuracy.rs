//! Each of lib's numerical routines beside its third-party counterpart,
//! both against an exact or certified answer: closed forms, the Hilbert
//! matrix's integer inverse, NIST's certified least-squares coefficients,
//! and values in arbitrary precision (ref/reference.bc). Each test prints
//! its row of README.md's tables (`cargo test -p math-bench -- --nocapture`)
//! and asserts what the row says, so that a change to either side that
//! moves a figure fails here.

use math_bench::*;

/// Prints one row: the case, our error, theirs.
fn row(case: &str, ours: f64, theirs: f64) {
    eprintln!("{case:<44} ours {ours:<10.2e} theirs {theirs:<10.2e}");
}

// Linear algebra.

/// The Hilbert matrix of orders 4 to 12 inverted, against its exact
/// integer inverse. Both are backward stable, so the forward error grows
/// with the condition number; ours refuses past a pivot of 1e-14.
#[test]
fn inverse_of_hilbert() {
    for n in [4, 6, 8, 10, 11, 12] {
        let (h, exact) = (hilbert(n), hilbert_inverse(n));
        let theirs = rel_matrix(&faer_inverse(&h), &exact);
        match math::matrix::inverse(&h) {
            Some(ours) => {
                let ours = rel_matrix(&ours, &exact);
                row(&format!("inverse: Hilbert {n}"), ours, theirs);
                // Within a factor of thirty of each other: elimination with
                // the same pivots, rounded differently.
                assert!(ours < 30.0 * theirs.max(1e-15) && theirs < 30.0 * ours.max(1e-15), "{ours} {theirs}");
            }
            None => {
                eprintln!("{:<44} ours refused (a pivot under 1e-14) theirs {theirs:.2e}", format!("inverse: Hilbert {n}"));
                assert!(n >= 11);
            }
        }
        if n <= 8 { assert!(theirs < 1e-5) }
    }
    // A well-conditioned matrix: both to rounding.
    let m: Vec<Vec<f64>> = (0..30).map(|i| (0..30).map(|j| if i == j { 4.0 } else { 1.0 / (1.0 + (i as f64 - j as f64).abs()) }).collect()).collect();
    let (ours, theirs) = (math::matrix::inverse(&m).unwrap(), faer_inverse(&m));
    let identity: Vec<Vec<f64>> = (0..30).map(|i| (0..30).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    let residual = |x: &[Vec<f64>]| rel_matrix(&(0..30).map(|i| (0..30).map(|j| (0..30).map(|k| m[i][k] * x[k][j]).sum()).collect::<Vec<f64>>()).collect::<Vec<_>>(), &identity);
    row("inverse: diagonally dominant 30, ‖AX − I‖", residual(&ours), residual(&theirs));
    assert!(residual(&ours) < 1e-14 && residual(&theirs) < 1e-14);
}

/// S λ = d with S = H⁻¹, exact in integers, so λ = H d exactly:
/// stats::discriminant::coefficients (the inverse, then a product, as
/// Fisher computed it) against faer's LU solve.
#[test]
fn solve_with_inverse_hilbert() {
    for n in [4, 6, 8, 10, 12] {
        let (s, h) = (hilbert_inverse(n), hilbert(n));
        let d: Vec<f64> = (0..n).map(|i| (i % 3) as f64 - 1.0 + 0.5 * i as f64).collect();
        let exact: Vec<f64> = h.iter().map(|r| r.iter().zip(&d).map(|(a, b)| a * b).sum()).collect();
        let ours = rel_vector(&stats::discriminant::coefficients(&s, &d).unwrap(), &exact);
        let theirs = rel_vector(&faer_solve(&s, &d), &exact);
        row(&format!("solve: H⁻¹ of order {n}"), ours, theirs);
        // Neither wins throughout: inverting then multiplying is not
        // backward stable as a solve is, but S's entries are integers
        // and the errors stay within the condition number's bound.
        assert!(ours < 30.0 * theirs.max(1e-15) && theirs < 30.0 * ours.max(1e-15), "{ours} {theirs}");
    }
}

/// NIST's certified problems and an overdetermined Hilbert system:
/// stats::regression::least_squares (our Householder QR, math::qr) beside
/// faer's QR, and the normal equations (least_squares_normal), which
/// square X's condition number, for comparison.
#[test]
fn least_squares_certified() {
    let show = |o: Option<f64>| o.map_or("refused".to_string(), |e| format!("{e:.2e}"));
    let l = longley();
    let theirs = rel_each(&faer_least_squares(&l.x, &l.y), &l.coefficients);
    let ours = rel_each(&stats::regression::least_squares(&l.x, &l.y, 0.0).unwrap().coefficients, &l.coefficients);
    let normal = stats::regression::least_squares_normal(&l.x, &l.y, 0.0).map(|f| rel_each(&f.coefficients, &l.coefficients));
    row("least squares: Longley (NIST)", ours, theirs);
    eprintln!("  normal equations {}", show(normal));
    assert!(theirs < 1e-7, "{theirs}");
    // QR-level: within a factor of 100 of faer's QR, where the normal
    // equations lose about half the digits.
    assert!(ours < 100.0 * theirs.max(1e-15), "{ours} {theirs}");
    assert!(normal.unwrap() > 1e3 * ours, "{normal:?} {ours}");
    let f = filip();
    let theirs = rel_each(&faer_least_squares(&f.x, &f.y), &f.coefficients);
    let pivoted = rel_each(&faer_least_squares_pivoted(&f.x, &f.y), &f.coefficients);
    let ours = stats::regression::least_squares(&f.x, &f.y, 0.0).map(|r| rel_each(&r.coefficients, &f.coefficients));
    let normal = stats::regression::least_squares_normal(&f.x, &f.y, 0.0).map(|r| rel_each(&r.coefficients, &f.coefficients));
    eprintln!("{:<44} ours {} theirs {theirs:.2e}", "least squares: Filip (NIST)", show(ours));
    eprintln!("  faer pivoted {pivoted:.2e}, normal equations {}", show(normal));
    let ours = ours.unwrap();
    assert!(ours < 100.0 * theirs, "{ours} {theirs}");
    assert!(ours < 1e-5, "{ours}");
    // Overdetermined Hilbert: 2k rows, k columns, the true coefficients 1.
    for k in [4, 6, 8, 10] {
        let x: Vec<Vec<f64>> = (0..2 * k).map(|i| (0..k).map(|j| 1.0 / (i + j + 1) as f64).collect()).collect();
        let y: Vec<f64> = x.iter().map(|r| r.iter().sum()).collect();
        let ones = vec![1.0; k];
        let theirs = rel_vector(&faer_least_squares(&x, &y), &ones);
        let ours = rel_vector(&stats::regression::least_squares(&x, &y, 0.0).unwrap().coefficients, &ones);
        let normal = stats::regression::least_squares_normal(&x, &y, 0.0).map(|f| rel_vector(&f.coefficients, &ones));
        row(&format!("least squares: Hilbert {}×{k}", 2 * k), ours, theirs);
        eprintln!("  normal equations {}", show(normal));
        assert!(ours < 100.0 * theirs.max(1e-15), "{ours} {theirs}");
        if k >= 6 { assert!(normal.is_none_or(|n| n > 100.0 * ours), "{normal:?} {ours}") }
    }
}

/// A well-conditioned regression of lib's usual size: both to rounding.
#[test]
fn least_squares_well_conditioned() {
    let (n, k) = (2000, 30);
    let mut g = math::random::SplitMix64(30);
    let x: Vec<Vec<f64>> = (0..n).map(|_| std::iter::once(1.0).chain((1..k).map(|_| g.normal())).collect()).collect();
    let beta: Vec<f64> = (0..k).map(|j| j as f64 / 10.0 - 1.0).collect();
    // y exactly X β (no noise): the answer is β.
    let y: Vec<f64> = x.iter().map(|r| r.iter().zip(&beta).map(|(a, b)| a * b).sum()).collect();
    let ours = rel_vector(&stats::regression::least_squares(&x, &y, 0.0).unwrap().coefficients, &beta);
    let theirs = rel_vector(&faer_least_squares(&x, &y), &beta);
    row("least squares: 2000×30 random normal", ours, theirs);
    assert!(ours < 1e-13 && theirs < 1e-13);
}

/// Walsh functions of period 8, w1 to w4: centred, orthogonal, of equal
/// norm, exact in binary. Columns a = w1, b = w2, c = w1 + ε w3, d = w4:
/// a and c correlate 1/√(1 + ε²) and are orthogonal to b and d, so a and
/// c have VIF exactly 1 + 1/ε², b and d exactly 1.
#[test]
fn vif_near_collinear() {
    let walsh = |p: [f64; 8]| (0..200).map(|i| p[i % 8]).collect::<Vec<f64>>();
    let a = walsh([1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0]);
    let b = walsh([1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0]);
    let w3 = walsh([1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0]);
    let d = walsh([1.0, 1.0, -1.0, -1.0, -1.0, -1.0, 1.0, 1.0]);
    for k in [2, 6, 10, 14, 16] {
        let eps = 2f64.powi(-k);
        let c: Vec<f64> = a.iter().zip(&w3).map(|(x, y)| x + eps * y).collect();
        let columns = vec![a.clone(), b.clone(), c, d.clone()];
        let big = 1.0 + 1.0 / (eps * eps);
        let exact = [big, 1.0, big, 1.0];
        let theirs = rel_each(&vif_qr(&columns), &exact);
        let v = stats::correlation::vif(&columns).unwrap();
        if v.iter().any(|x| x.is_infinite()) {
            eprintln!("{:<44} ours infinite (by its 1e-10 rule) theirs {theirs:.2e}", format!("VIF: ε = 2^-{k}, exact {big:.3e}"));
            assert!(big > 1e9);
        } else {
            let ours = rel_each(&v, &exact);
            row(&format!("VIF: ε = 2^-{k}, exact {big:.3e}"), ours, theirs);
        }
        assert!(theirs < 1e-6, "{theirs}");
    }
}

/// Pearson's r of data far from the origin, against the same data shifted
/// to it (r is shift-invariant; the shifted sums are exact).
#[test]
fn pearson_far_from_origin() {
    let n = 1000;
    let xs: Vec<f64> = (0..n).map(|i| (i % 37) as f64).collect();
    let ys: Vec<f64> = (0..n).map(|i| ((i * 7) % 41) as f64 + (i % 37) as f64 / 2.0).collect();
    let exact = stats::correlation::pearson(&xs, &ys).unwrap();
    for offset in [0.0, 1e6, 1e9, 1e12] {
        let x: Vec<f64> = xs.iter().map(|v| v + offset).collect();
        let y: Vec<f64> = ys.iter().map(|v| v + offset).collect();
        let ours = rel(stats::correlation::pearson(&x, &y).unwrap(), exact);
        let theirs = rel(statrs_pearson(&x, &y), exact);
        row(&format!("Pearson r: offset {offset:e}"), ours, theirs);
        assert!(ours < 1e-11 && theirs < 1e-6, "{ours} {theirs}");
    }
}

// Special functions.

const LN_GAMMA_AT: [f64; 18] = [0.125, 0.25, 0.375, 0.5, 0.75, 0.9990234375, 1.0009765625, 1.5, 1.9990234375,
    2.0009765625, 2.5, 3.75, 7.5, 10.0, 33.25, 100.0, 1000.0, 100000.0];

/// ln Γ against Stirling's series in 90 digits. Both are Lanczos sums
/// (ours g = 7 with nine terms, statrs Pugh's g ≈ 10.9 with eleven), and
/// both lose relative accuracy near the zeros of ln Γ at 1 and 2.
#[test]
fn ln_gamma_against_references() {
    let r = references();
    let (mut ours_away, mut theirs_away, mut ours_near, mut theirs_near) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for (i, &x) in LN_GAMMA_AT.iter().enumerate() {
        let (o, t) = (rel(math::special::ln_gamma(x), r[i]), rel(statrs::function::gamma::ln_gamma(x), r[i]));
        eprintln!("  ln Γ({x}): ours {o:.2e} theirs {t:.2e}");
        if (x - 1.0).abs() < 0.01 || (x - 2.0).abs() < 0.01 { ours_near = ours_near.max(o); theirs_near = theirs_near.max(t) } else { ours_away = ours_away.max(o); theirs_away = theirs_away.max(t) }
    }
    row("ln Γ: away from 1 and 2", ours_away, theirs_away);
    row("ln Γ: within 0.001 of 1 or 2", ours_near, theirs_near);
    assert!(ours_away < 1e-13 && theirs_away < 1e-13);
}

const PQ_AT: [(f64, f64); 14] = [(0.5, 0.125), (0.5, 2.0), (0.25, 0.0009765625), (1.0, 1.0), (2.5, 1.0), (2.5, 10.0), (5.0, 5.0),
    (10.0, 3.0), (10.0, 30.0), (50.0, 45.0), (50.0, 60.0), (100.0, 100.0), (20.0, 1.0), (3.0, 40.0)];

/// P(a, x) and Q(a, x) = 1 − P against their series in 90 digits. Ours
/// offers Q only as 1 − P (or through the χ² tail); the relative error of
/// a small Q is where the methods part.
#[test]
fn incomplete_gamma_against_references() {
    let r = references();
    let (mut op, mut tp, mut oq, mut tq) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for (i, &(a, x)) in PQ_AT.iter().enumerate() {
        let (p, q) = (r[18 + 2 * i], r[19 + 2 * i]);
        let (o, t) = (rel(math::special::gamma_p(a, x), p), rel(statrs::function::gamma::gamma_lr(a, x), p));
        // Our Q as a caller would get it: the χ² tail at df = 2a, 2x.
        let (oqi, tqi) = (rel(math::special::chi_squared_tail(2.0 * a, 2.0 * x), q), rel(statrs::function::gamma::gamma_ur(a, x), q));
        eprintln!("  P({a}, {x}) = {p:.3e}: ours {o:.2e} theirs {t:.2e}; Q = {q:.3e}: ours {oqi:.2e} theirs {tqi:.2e}");
        op = op.max(o); tp = tp.max(t); oq = oq.max(oqi); tq = tq.max(tqi);
    }
    row("P(a, x), 14 points", op, tp);
    row("Q(a, x), 14 points", oq, tq);
    assert!(op < 1e-12 && tp < 1e-12);
}

const TAIL_AT: [(f64, f64); 8] = [(1.0, 3.841796875), (3.0, 0.5), (10.0, 18.3125), (10.0, 60.0), (30.0, 15.0), (100.0, 150.0), (5.0, 100.0), (2.0, 0.0009765625)];

#[test]
fn chi_squared_tail_against_references() {
    use statrs::distribution::{ChiSquared, ContinuousCDF};
    let r = references();
    let (mut o, mut t) = (0.0f64, 0.0f64);
    for (i, &(df, x)) in TAIL_AT.iter().enumerate() {
        let exact = r[46 + i];
        let (oi, ti) = (rel(math::special::chi_squared_tail(df, x), exact), rel(ChiSquared::new(df).unwrap().sf(x), exact));
        eprintln!("  χ²({df}) beyond {x} = {exact:.3e}: ours {oi:.2e} theirs {ti:.2e}");
        o = o.max(oi); t = t.max(ti);
    }
    row("χ² tail, 8 points", o, t);
    assert!(o < 1e-12, "{o}");
}

const PHI_AT: [f64; 12] = [-10.0, -8.0, -5.0, -3.0, -1.5, -0.5, -0.0009765625, 0.5, 1.0, 2.0, 3.5, 6.0];

/// Φ in lib (math::special::normal_cdf, the one normal tail that
/// stats::fisher::two_sided and stats::discriminant::normal_upper_tail
/// also use; and erfc from it), the old ½ ± ½ P(½, z²/2), and statrs'
/// erfc and libm's, against P(½, z²/2) in 90 digits.
#[test]
fn normal_distribution_against_references() {
    let r = references();
    let mut worst = [0.0f64; 6];
    for (i, &z) in PHI_AT.iter().enumerate() {
        let exact = r[54 + i];
        let t = -z / std::f64::consts::SQRT_2;
        let half = 0.5 * math::special::gamma_p(0.5, z * z / 2.0);
        let errs = [
            rel(math::special::normal_cdf(z), exact),
            rel(0.5 * math::special::erfc(t), exact),
            // two_sided(x) = 2(1 − Φ(|x|)): Φ(z) for z < 0 is half of it.
            if z < 0.0 { rel(stats::fisher::two_sided(z) / 2.0, exact) } else { rel(1.0 - stats::fisher::two_sided(z) / 2.0, exact) },
            rel(if z >= 0.0 { 0.5 + half } else { 0.5 - half }, exact),
            rel(0.5 * statrs::function::erf::erfc(t), exact),
            rel(0.5 * libm::erfc(t), exact),
        ];
        eprintln!("  Φ({z}) = {exact:.4e}: normal_cdf {:.1e} erfc {:.1e} fisher {:.1e} ½±½P {:.1e} statrs {:.1e} libm {:.1e}", errs[0], errs[1], errs[2], errs[3], errs[4], errs[5]);
        for k in 0..6 { worst[k] = worst[k].max(errs[k]) }
        // Φ(−10) and Φ(−8), where ½ − ½P has no digits left.
        if z <= -8.0 { assert!(errs[0] < 1e-13 && errs[1] < 1e-13, "{z}: {errs:?}") }
    }
    row("Φ: math::special::normal_cdf vs libm", worst[0], worst[5]);
    row("Φ: math::special::erfc vs libm", worst[1], worst[5]);
    row("Φ: stats::fisher::two_sided vs libm", worst[2], worst[5]);
    row("Φ: ½ ± ½ P(½, z²/2) vs libm", worst[3], worst[5]);
    row("Φ: statrs' erfc vs libm", worst[4], worst[5]);
    // ½ ± ½ P(½, z²/2), the old normal_cdf: below about −5 it cancels.
    assert!(worst[3] > 1e-2, "{}", worst[3]);
    assert!(worst[0] < 1e-13 && worst[1] < 1e-13 && worst[2] < 1e-13 && worst[5] < 1e-13);
    // statrs' erfc, directly: erfc 1 = 0.157299207050285130658779364917…
    let e1 = rel(statrs::function::erf::erfc(1.0), 0.157_299_207_050_285_130_658_779_364_917);
    eprintln!("  erfc(1): statrs {e1:.1e} libm {:.1e}", rel(libm::erfc(1.0), 0.157_299_207_050_285_130_658_779_364_917));
}

const ARTANH_AT: [f64; 7] = [9.313225746154785e-10, 0.0009765625, 0.125, 0.5, 0.875, 0.9990234375, 0.9999990463256836];

/// Fisher's z: stats::fisher::z (now std's atanh) and ½ ln((1 + r)/(1 − r))
/// as he wrote it, against the references.
#[test]
fn fisher_z_against_references() {
    let r = references();
    let (mut o, mut w, mut t) = (0.0f64, 0.0f64, 0.0f64);
    for (i, &x) in ARTANH_AT.iter().enumerate() {
        let exact = r[66 + i];
        let (oi, wi, ti) = (rel(stats::fisher::z(x), exact), rel(0.5 * ((1.0 + x) / (1.0 - x)).ln(), exact), rel(x.atanh(), exact));
        eprintln!("  z({x}): ours {oi:.2e} as written {wi:.2e} std {ti:.2e}");
        o = o.max(oi); w = w.max(wi); t = t.max(ti);
    }
    row("Fisher's z vs f64::atanh", o, t);
    row("½ ln((1 + r)/(1 − r)) vs f64::atanh", w, t);
    assert!(o < 1e-15 && w > 1e-10, "{o} {w}");
    assert!(t < 1e-15);
}

const DENSITY_AT: [(f64, f64, f64); 8] = [(0.25, 0.0, 4.0), (-0.5, 0.0, 10.0), (0.5, 0.5, 5.0), (0.75, 0.625, 10.0),
    (0.875, 0.75, 27.0), (0.25, -0.5, 15.0), (0.9375, 0.875, 53.0), (0.5, 0.25, 100.0)];

/// The exact density of r: Fisher's integral by our Gauss–Legendre panels,
/// the same integral by the quadrature crate's tanh-sinh, both against
/// Hotelling's hypergeometric series in 90 digits.
#[test]
fn fisher_density_against_references() {
    let r = references();
    let (mut o, mut t) = (0.0f64, 0.0f64);
    for (i, &(x, rho, n)) in DENSITY_AT.iter().enumerate() {
        let exact = r[73 + i];
        let theirs = {
            let (a, m) = (rho * x, n - 1.0);
            // ∫₀^∞ dt / (cosh t − a)^m, scaled by (1 − a)^m so the integrand
            // is at most 1.
            let g = |t: f64| (-m * ((t.cosh() - a) / (1.0 - a)).ln()).exp();
            let integral = quadrature::integrate(g, 0.0, 40.0, 1e-15).integral * (1.0 - a).powf(-m);
            (n - 2.0) / std::f64::consts::PI * (1.0 - rho * rho).powf((n - 1.0) / 2.0) * (1.0 - x * x).powf((n - 4.0) / 2.0) * integral
        };
        let (oi, ti) = (rel(stats::fisher::density(x, rho, n), exact), rel(theirs, exact));
        eprintln!("  density r {x} ρ {rho} n {n} = {exact:.6}: ours {oi:.2e} tanh-sinh {ti:.2e}");
        o = o.max(oi); t = t.max(ti);
    }
    row("Fisher's exact density of r", o, t);
    assert!(o < 1e-12 && t < 1e-10, "{o} {t}");
}

// Quadrature.

/// series::nonsense::curve_frequency is Simpson's rule on 2000 strips of
/// (1 − x²)^m: against B(½, m + 1) and against tanh-sinh. Where m is not
/// a whole number the integrand's derivatives blow up at ±1 and Simpson's
/// h⁴ is lost.
#[test]
fn simpson_against_closed_forms() {
    use std::f64::consts::PI;
    // ∫₋₁¹ (1 − x²)^m dx = B(½, m + 1).
    let cases = [(0.5, PI / 2.0), (1.5, 3.0 * PI / 8.0), (2.0, 16.0 / 15.0), (7.0, 2f64.powi(15) * 5040.0 * 5040.0 / 1_307_674_368_000.0)];
    let (mut o_smooth, mut t_smooth, mut o_rough, mut t_rough) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for (m, exact) in cases {
        let ours = rel(series::nonsense::curve_frequency(1.0, m, 1.0, -1.0, 1.0), exact);
        let theirs = rel(quadrature::integrate(|x: f64| (1.0 - x * x).max(0.0).powf(m), -1.0, 1.0, 1e-15).integral, exact);
        eprintln!("  ∫(1 − x²)^{m}: Simpson {ours:.2e} tanh-sinh {theirs:.2e}");
        if m.fract() == 0.0 { o_smooth = o_smooth.max(ours); t_smooth = t_smooth.max(theirs) } else { o_rough = o_rough.max(ours); t_rough = t_rough.max(theirs) }
    }
    row("Simpson ×2000: whole m", o_smooth, t_smooth);
    row("Simpson ×2000: m = ½, 3/2 (endpoint singular)", o_rough, t_rough);
    assert!(o_smooth < 1e-12 && t_smooth < 1e-12);
    assert!(o_rough > 1e-8, "Simpson loses its order at a √ endpoint");
}

/// math::calculus::volume_integral, the midpoint rule, on ∫ e^(x+y+z) over
/// the unit cube, (e − 1)³; against tanh-sinh nested three deep. Its error
/// falls as 1/n², as the rule's should.
#[test]
fn midpoint_volume_against_closed_form() {
    use math::vector::Vec3;
    let exact = (std::f64::consts::E - 1.0).powi(3);
    let f = |p: Vec3| (p.x + p.y + p.z).exp();
    let de = |g: &dyn Fn(f64) -> f64| quadrature::integrate(g, 0.0, 1.0, 1e-14).integral;
    let theirs = rel(de(&|x| de(&|y| de(&|z| (x + y + z).exp()))), exact);
    let mut last = f64::INFINITY;
    for n in [8, 16, 32, 64] {
        let ours = rel(math::calculus::volume_integral(&f, Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0), n), exact);
        row(&format!("midpoint: unit cube, {n}³ cells"), ours, theirs);
        assert!(ours < last / 3.5, "second order: {last} → {ours}");
        last = ours;
    }
    assert!(theirs < 1e-12);
}

/// The 16-point Gauss–Legendre panels behind stats::fisher::expectation:
/// the density's total, which should be 1.
#[test]
fn gauss_legendre_total_probability() {
    let mut worst = 0.0f64;
    for n in [4.0, 10.0, 27.0, 100.0] {
        for rho in [0.0, 0.5, 0.9] { worst = worst.max(rel(stats::fisher::expectation(&|_| 1.0, rho, n), 1.0)) }
    }
    row("Gauss–Legendre: ∫ density = 1", worst, f64::NAN);
    assert!(worst < 1e-10);
}

// Derivatives of fields: no third-party counterpart (finite-difference
// crates exist, none standard); against the exact derivatives.

/// Central differences at math::calculus::H = 1e-5 and at each
/// operator's best step: first differences' error ~ ε/h + h², the
/// Laplacian's second difference ~ ε/h² + h².
#[test]
fn finite_differences_against_exact() {
    use math::calculus::{curl, divergence, gradient, laplacian, H};
    use math::vector::Vec3;
    let f = |p: Vec3| (p.x * p.y).sin() + p.z * p.z * p.x + (0.5 * p.y).exp();
    let grad = |p: Vec3| Vec3::new(p.y * (p.x * p.y).cos() + p.z * p.z, p.x * (p.x * p.y).cos() + 0.5 * (0.5 * p.y).exp(), 2.0 * p.z * p.x);
    let lap = |p: Vec3| -(p.x * p.x + p.y * p.y) * (p.x * p.y).sin() + 0.25 * (0.5 * p.y).exp() + 2.0 * p.x;
    let a = |p: Vec3| Vec3::new(p.y * p.z.sin(), p.x * p.x * p.z, (p.x * p.y).cos());
    let div_a = |_: Vec3| 0.0 + 0.0 + 0.0; // ∂/∂x (y sin z) + ∂/∂y (x² z) + ∂/∂z cos(xy)
    let curl_a = |p: Vec3| Vec3::new(-p.x * (p.x * p.y).sin() - p.x * p.x, p.y * p.z.cos() + p.y * (p.x * p.y).sin(), 2.0 * p.x * p.z - p.z.sin());
    let points = [Vec3::new(0.3, -0.7, 0.2), Vec3::new(1.1, 0.4, -0.9), Vec3::new(-0.6, 1.3, 0.5)];
    for h in [H, 1e-4, 1e-3, 6e-6] {
        let (mut g, mut c, mut d, mut l) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for &p in &points {
            g = g.max((gradient(&f, p, h) - grad(p)).norm() / grad(p).norm());
            c = c.max((curl(&a, p, h) - curl_a(p)).norm() / curl_a(p).norm());
            d = d.max((divergence(&a, p, h) - div_a(p)).abs());
            l = l.max(rel(laplacian(&f, p, h), lap(p)));
        }
        eprintln!("  h {h:e}: gradient {g:.1e} curl {c:.1e} divergence (abs) {d:.1e} Laplacian {l:.1e}");
        if h == H {
            row("gradient, h = H = 1e-5", g, f64::NAN);
            row("curl, h = H", c, f64::NAN);
            row("Laplacian, h = H", l, f64::NAN);
            assert!(g < 1e-9 && c < 1e-9);
            assert!(l > 1e-7, "the Laplacian at h = 1e-5 is rounding, not truncation");
        }
        if h == 1e-3 { row("Laplacian, h = 1e-3", l, f64::NAN); assert!(l < 1e-6) }
        if h == math::calculus::H_LAPLACIAN { row("Laplacian, h = H_LAPLACIAN = 1e-4", l, f64::NAN); assert!(l < 1e-7, "{l}") }
    }
}

/// math::ode::streamline (RK4, arc length) around a vortex, against the
/// circle: after one turn of 2π its error, for N steps, falls as 1/N⁴.
#[test]
fn rk4_order_four() {
    use math::vector::Vec3;
    let f = |p: Vec3| Vec3::new(-p.y, p.x, 0.0);
    let mut last = f64::INFINITY;
    for n in [25, 50, 100, 200, 400] {
        let line = math::ode::streamline(&f, Vec3::X, 2.0 * std::f64::consts::PI / n as f64, n, None);
        let err = line.last().unwrap().distance(Vec3::X);
        row(&format!("RK4: one turn in {n} steps"), err, f64::NAN);
        eprintln!("  halving the step divides the error by {:.2}", last / err);
        // Toward 2⁴ = 16 from below as the step shrinks (11.5, 10.7,
        // 13.6, 14.8).
        if n == 400 { assert!(last / err > 13.0 && last / err < 17.0) }
        last = err;
    }
}

// Random numbers.

/// math::random::SplitMix64 against rand_xoshiro's, from Vigna's reference
/// code: the same seed, the same stream, bit for bit.
#[test]
fn splitmix64_matches_the_reference() {
    use generators::*;
    for seed in [0u64, 1, 1921, u64::MAX] {
        let (mut ours, mut theirs) = (math::random::SplitMix64(seed), SplitMix64::from_seed(seed.to_le_bytes()));
        for _ in 0..10_000 { assert_eq!(ours.next(), theirs.next_u64()) }
    }
    eprintln!("{:<44} identical for 10,000 outputs × 4 seeds", "SplitMix64 vs rand_xoshiro");
}

/// Box–Muller (ours) and the ziggurat (rand_distr) against Φ: the
/// Kolmogorov–Smirnov distance of a million deviates, and the share beyond
/// 3 and 4 against 2(1 − Φ). Both are exact methods; what differs is the
/// uniforms they are fed.
#[test]
fn normal_deviates_against_phi() {
    use generators::*;
    const N: usize = 1_000_000;
    let ks = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        let n = v.len() as f64;
        let d = v.iter().enumerate().map(|(i, &x)| {
            let p = 0.5 * statrs::function::erf::erfc(-x / std::f64::consts::SQRT_2);
            (p - i as f64 / n).abs().max(((i + 1) as f64 / n - p).abs())
        }).fold(0.0, f64::max);
        let beyond = |k: f64| v.iter().filter(|x| x.abs() > k).count() as f64 / n;
        (d, beyond(3.0), beyond(4.0))
    };
    let mut g = math::random::SplitMix64(7);
    let ours = ks((0..N).map(|_| g.normal()).collect());
    let mut x = Xoshiro256PlusPlus::seed_from_u64(7);
    let theirs = ks((0..N).map(|_| { let z: f64 = StandardNormal.sample(&mut x); z }).collect());
    let (p3, p4) = (statrs::function::erf::erfc(3.0 / std::f64::consts::SQRT_2), statrs::function::erf::erfc(4.0 / std::f64::consts::SQRT_2));
    eprintln!("  beyond 3: ours {:.3e} theirs {:.3e} exact {p3:.3e}; beyond 4: ours {:.3e} theirs {:.3e} exact {p4:.3e}", ours.1, theirs.1, ours.2, theirs.2);
    row("normal deviates: KS distance, 10⁶", ours.0, theirs.0);
    // The KS distance's 1% critical value for 10⁶ is 1.63/√10⁶.
    assert!(ours.0 < 1.63e-3 && theirs.0 < 1.63e-3);
}

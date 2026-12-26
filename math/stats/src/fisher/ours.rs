//! Ours, not the papers': the formulae checked against the exact density
//! by quadrature, and by simulation.

use super::*;

fn expect(g: &dyn Fn(f64) -> f64, rho: f64, n: f64) -> f64 { expectation(g, rho, n) }

/// The density integrates to 1, and for n = 4 its mean is formula III
/// (1915, p. 517) to quadrature's precision.
#[test]
fn density_integrates_to_one() {
    for n in [4.0, 5.0, 8.0, 10.0, 15.0, 27.0, 53.0] {
        for rho in [-0.8, 0.0, 0.4, 0.6608, 0.8, 0.95] {
            let total = expect(&|_| 1.0, rho, n);
            assert!((total - 1.0).abs() < 1e-8, "n {n} ρ {rho}: {total}");
        }
    }
    for rho in [0.1, 0.3, 0.5, 0.6608, 0.9, 0.95] {
        let mean = expect(&|r| r, rho, 4.0);
        assert!((mean - mean_four(rho)).abs() < 1e-8, "ρ {rho}: {mean} against {}", mean_four(rho));
    }
}

/// 1915 §2's other check: with ρ = 0 the density is "Student's" form,
/// (1 − r²)^((n−4)/2) / B(½, (n−2)/2).
#[test]
fn density_at_rho_zero() {
    for n in [4.0f64, 6.0, 10.0] {
        // B(½, (n−2)/2) by the integral itself, then the shape.
        let shape = |r: f64| (1.0 - r * r).powf((n - 4.0) / 2.0);
        let norm = gauss(&|z: f64| { let c = z.cosh(); shape(z.tanh()) / (c * c) }, -40.0, 40.0, 640);
        for r in [-0.7, 0.0, 0.3, 0.9] {
            assert!((density(r, 0.0, n) - shape(r) / norm).abs() < 1e-9);
        }
    }
}

/// 1921 §3, p. 13: the moments of z about ζ, to the order he gives them,
/// against the exact density; and 1/(n − 3), his standard error squared.
#[test]
fn z_moments_against_the_exact_density() {
    for n in [10.0f64, 15.0, 27.0, 53.0] {
        for rho in [0.0, 0.4, 0.8] {
            let zeta = z(rho);
            let mean = expect(&|r| z(r), rho, n) - zeta;
            let var = expect(&|r| (z(r) - zeta - mean).powi(2), rho, n);
            let m = n - 1.0;
            let his_mean = rho / (2.0 * m) * (1.0 + (1.0 + rho * rho) / (8.0 * m));
            let his_var = (1.0 + (4.0 - rho * rho) / (2.0 * m) + (176.0 - 21.0 * rho * rho - 21.0 * rho.powi(4)) / (48.0 * m * m)) / m;
            eprintln!("n {n} ρ {rho}: mean z − ζ {mean:.6} (his {his_mean:.6}), var {var:.6} (his {his_var:.6}, 1/(n−3) {:.6})", 1.0 / (n - 3.0));
            // The leading terms hold: the mean is ρ/(2(n − 1)) to 1/(n−1)²,
            // the variance his series to 1/(n−1)³. His next terms don't:
            // the exact mean's second term is near ρ(5 + ρ²)/(8(n − 1)²)
            // (0.26 and 0.58 at ρ = 0.4, 0.8, scaled by (n − 1)², against
            // his ρ(1 + ρ²)/(16(n − 1)²), 0.029 and 0.082), and the
            // variance leaves a residual of order ρ²/(n − 1)³.
            let first = rho / (2.0 * m);
            let second = (mean - first) * m * m;
            eprintln!("  scaled: (mean − ρ/2(n−1))·(n−1)² {second:.3}, his second term·(n−1)² {:.3}, (var − his)·(n−1)³ {:.3}",
                (his_mean - first) * m * m, (var - his_var) * m.powi(3));
            assert!((mean - first).abs() < 1.5 / (m * m));
            if n >= 27.0 { assert!((second - rho * (5.0 + rho * rho) / 8.0).abs() < 0.03, "{second}") }
            assert!((var - his_var).abs() < 1.0 / m.powi(3));
            // 1/(n − 3) within a few per cent at n = 10, closer as n grows.
            assert!((var * (n - 3.0) - 1.0).abs() < 0.6 / n);
        }
    }
}

/// 1915 p. 518–519: the moments of t = r/√(1 − r²) against the exact
/// density, where they exist (the fourth needs n > 6).
#[test]
fn t_moments_against_the_exact_density() {
    for n in [8.0f64, 13.0, 23.0] {
        for tau2 in [0.0, 0.3, 1.0, 10.0] {
            let tau = f64::sqrt(tau2);
            let rho = tau / (1.0 + tau2).sqrt();
            let t = |r: f64| r / (1.0 - r * r).sqrt();
            let mean = expect(&|r| t(r), rho, n);
            let m = |k: i32| expect(&|r| (t(r) - mean).powi(k), rho, n);
            let (m2, m3, m4) = (m(2), m(3), m(4));
            eprintln!("n {n} τ² {tau2}: t̄ {mean:.5} ({:.5}), σ² {m2:.5} ({:.5}), μ3 {m3:.5} ({:.5}), μ4 {m4:.5} (printed formula {:.5})",
                t_mean(tau, n), t_variance(tau, n), t_third(tau, n), t_fourth(tau, n));
            assert!((mean - t_mean(tau, n)).abs() < 1e-6 * (1.0 + mean.abs()));
            assert!((m2 / t_variance(tau, n) - 1.0).abs() < 1e-6);
            assert!((m3 - t_third(tau, n)).abs() < 1e-5 * (1.0 + m3.abs()));
            // The fourth moment is his printed formula with its last term
            // divided by 6 ((n − 2)(3n² − 11n + 12)τ⁴/((n − 3)⁴(n − 5))),
            // which is also what his Table of β2 was computed from.
            assert!((m4 - fourth_as_tabled(tau, n)).abs() < 1e-5 * m4, "{m4} {}", fourth_as_tabled(tau, n));
            if tau2 > 0.0 { assert!(t_fourth(tau, n) > m4 * 1.002) }
        }
    }
}

/// Ours: 1915 p. 519's β2 σ⁴ with the last term's 6 removed, the form
/// that agrees with the exact density and with his Table of β2.
pub(super) fn fourth_as_tabled(tau: f64, n: f64) -> f64 {
    let t2 = tau * tau;
    t_fourth(tau, n) - 3.0 / ((n - 4.0) * (n - 6.0))
        * 5.0 * (n - 2.0) * (3.0 * n * n - 11.0 * n + 12.0) * t2 * t2 / ((n - 3.0).powi(4) * (n - 5.0))
}

/// Ours: seeded samples of n pairs from a normal population with
/// correlation ρ. z's distribution is near normal where r's is skew, and
/// the interval tanh(z ∓ 1.96/√(n − 3)) covers ρ about 95% of the time.
#[test]
fn simulation_small_samples() {
    use crate::correlation::pearson;
    use crate::ratios::tests::SplitMix64;
    const SAMPLES: usize = 20_000;
    const K: f64 = 1.959_963_984_540_054;
    // Skewness and kurtosis (β1 as √β1, with its sign; β2) of a sample.
    let shape = |v: &[f64]| {
        let n = v.len() as f64;
        let mean = v.iter().sum::<f64>() / n;
        let m = |k: i32| v.iter().map(|x| (x - mean).powi(k)).sum::<f64>() / n;
        (mean, m(3) / m(2).powf(1.5), m(4) / (m(2) * m(2)))
    };
    let mut g = SplitMix64(1921);
    for n in [10usize, 15, 27] {
        for rho in [0.0, 0.4, 0.8] {
            let (mut rs, mut zs, mut covered) = (Vec::with_capacity(SAMPLES), Vec::with_capacity(SAMPLES), 0);
            for _ in 0..SAMPLES {
                let x: Vec<f64> = (0..n).map(|_| g.normal()).collect();
                let y: Vec<f64> = x.iter().map(|x| rho * x + (1.0 - rho * rho).sqrt() * g.normal()).collect();
                let r = pearson(&x, &y).unwrap();
                let (lo, hi) = interval(r, n as f64, K).unwrap();
                if lo < rho && rho < hi { covered += 1 }
                rs.push(r);
                zs.push(z(r));
            }
            let (r_mean, r_skew, r_kurt) = shape(&rs);
            let (z_mean, z_skew, z_kurt) = shape(&zs);
            let coverage = covered as f64 / SAMPLES as f64;
            eprintln!("n {n} ρ {rho}: r mean {r_mean:.4} skew {r_skew:+.3} β2 {r_kurt:.3}; z − ζ {:.4} (ρ/2(n−1) {:.4}) skew {z_skew:+.3} β2 {z_kurt:.3}; sd {:.4} (1/√(n−3) {:.4}); coverage {coverage:.4}",
                z_mean - z(rho), rho / (2.0 * (n as f64 - 1.0)),
                (zs.iter().map(|v| (v - z_mean).powi(2)).sum::<f64>() / SAMPLES as f64).sqrt(), standard_error(n as f64));
            // Sampling error of a skewness from 20,000 is about 0.02, of a
            // β2 about 0.04, of a coverage near 0.95 about 0.0015.
            assert!(z_skew.abs() < 0.06, "{z_skew}");
            // "Slightly leptokurtic" (1921, p. 14): β2 near 3 + 2/(n − 1).
            assert!((z_kurt - 3.0 - 2.0 / (n as f64 - 1.0)).abs() < 0.15, "{z_kurt}");
            if rho > 0.0 { assert!(r_skew < -0.1 && r_skew.abs() > 3.0 * z_skew.abs(), "{r_skew} {z_skew}") }
            assert!((coverage - 0.95).abs() < 0.008, "{coverage}");
            // The mean of z against the exact density's (its standard error
            // about 0.37/√20,000 = 0.0026 at n = 10).
            let exact = expectation(&|r| z(r), rho, n as f64);
            assert!((z_mean - exact).abs() < 3.0 * standard_error(n as f64) / (SAMPLES as f64).sqrt(), "{z_mean} {exact}");
        }
    }
}

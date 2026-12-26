//! Each routine's time beside its third-party counterpart's, in plain std:
//! the best of several runs of many calls each, so that the figure is the
//! machine's speed, not the scheduler's. Sizes are the ones lib uses:
//! regressions of a few dozen columns and a few thousand rows, matrices of
//! four to a hundred, fields on grids of 32³ to 64³.
//!
//!     cargo run --release -p math-bench --example bench
//!
//! Prints markdown rows: the routine, ours, theirs, theirs/ours.

use math::vector::Vec3;
use math_bench::generators::*;
use math_bench::*;
use std::hint::black_box;
use std::time::Instant;

/// The best time of `runs` runs of `reps` calls, per call, in seconds.
fn best(runs: usize, reps: usize, mut f: impl FnMut()) -> f64 {
    (0..runs).map(|_| {
        let t = Instant::now();
        for _ in 0..reps { f() }
        t.elapsed().as_secs_f64() / reps as f64
    }).fold(f64::INFINITY, f64::min)
}

fn show(s: f64) -> String {
    if s >= 1e-3 { format!("{:.2} ms", s * 1e3) } else if s >= 1e-6 { format!("{:.2} µs", s * 1e6) } else { format!("{:.1} ns", s * 1e9) }
}

fn row(what: &str, ours: f64, theirs: Option<f64>) {
    match theirs {
        Some(t) => println!("| {what} | {} | {} | {:.2} |", show(ours), show(t), t / ours),
        None => println!("| {what} | {} | – | – |", show(ours)),
    }
}

fn dominant(k: usize) -> Vec<Vec<f64>> {
    (0..k).map(|i| (0..k).map(|j| if i == j { k as f64 } else { 1.0 / (1.0 + (i as f64 - j as f64).abs()) }).collect()).collect()
}

fn regression(n: usize, k: usize, seed: u64) -> (Vec<Vec<f64>>, Vec<f64>) {
    let mut g = math::random::SplitMix64(seed);
    let x: Vec<Vec<f64>> = (0..n).map(|_| std::iter::once(1.0).chain((1..k).map(|_| g.normal())).collect()).collect();
    let y = x.iter().map(|r| r.iter().sum::<f64>() + g.normal()).collect();
    (x, y)
}

fn main() {
    println!("| routine | ours | theirs | theirs/ours |\n|---|---|---|---|");

    // Linear algebra.
    for (k, reps) in [(4, 20_000), (10, 5_000), (30, 300), (100, 10)] {
        let m = dominant(k);
        let ours = best(5, reps, || { black_box(math::matrix::inverse(black_box(&m))); });
        let theirs = best(5, reps, || { black_box(faer_inverse(black_box(&m))); });
        row(&format!("inverse {k}×{k} (faer LU)"), ours, Some(theirs));
    }
    for (k, reps) in [(4, 20_000), (30, 300)] {
        let m = dominant(k);
        let d: Vec<f64> = (0..k).map(|i| i as f64).collect();
        let ours = best(5, reps, || { black_box(stats::discriminant::coefficients(black_box(&m), black_box(&d))); });
        let theirs = best(5, reps, || { black_box(faer_solve(black_box(&m), black_box(&d))); });
        row(&format!("solve {k}×{k}: inverse·d vs faer LU solve"), ours, Some(theirs));
    }
    for (n, k, reps) in [(16, 7, 5_000), (200, 7, 1_000), (2000, 30, 20), (5000, 60, 3)] {
        let (x, y) = regression(n, k, 1);
        let ours = best(5, reps, || { black_box(stats::regression::least_squares(black_box(&x), black_box(&y), 0.0)); });
        let theirs = best(5, reps, || { black_box(faer_least_squares(black_box(&x), black_box(&y))); });
        row(&format!("least squares {n}×{k} (faer QR)"), ours, Some(theirs));
    }
    {
        let (x, _) = regression(2000, 30, 2);
        let columns: Vec<Vec<f64>> = (1..30).map(|j| x.iter().map(|r| r[j]).collect()).collect();
        let ours = best(3, 2, || { black_box(stats::correlation::vif(black_box(&columns))); });
        let theirs = best(3, 2, || { black_box(vif_qr(black_box(&columns))); });
        row("VIF, 29 columns × 2000 (faer QR)", ours, Some(theirs));
    }
    {
        let mut g = math::random::SplitMix64(3);
        let x: Vec<f64> = (0..10_000).map(|_| g.normal()).collect();
        let y: Vec<f64> = x.iter().map(|v| v + g.normal()).collect();
        let ours = best(5, 200, || { black_box(stats::correlation::pearson(black_box(&x), black_box(&y))); });
        let theirs = best(5, 200, || { black_box(statrs_pearson(black_box(&x), black_box(&y))); });
        row("Pearson r, 10⁴ pairs (statrs)", ours, Some(theirs));
    }

    // Special functions: a sweep of arguments, per call.
    let xs: Vec<f64> = (1..=1000).map(|i| i as f64 * 0.05).collect();
    let per = |f: &dyn Fn(f64) -> f64| best(5, 20, || for &x in &xs { black_box(f(black_box(x))); }) / xs.len() as f64;
    row("ln Γ (statrs)", per(&math::special::ln_gamma), Some(per(&statrs::function::gamma::ln_gamma)));
    row("P(a, x), a = 2.5 (statrs gamma_lr)", per(&|x| math::special::gamma_p(2.5, x)), Some(per(&|x| statrs::function::gamma::gamma_lr(2.5, x))));
    row("P(a, x), a = 50 (statrs gamma_lr)", per(&|x| math::special::gamma_p(50.0, x)), Some(per(&|x| statrs::function::gamma::gamma_lr(50.0, x))));
    {
        use statrs::distribution::{ChiSquared, ContinuousCDF};
        let c = ChiSquared::new(10.0).unwrap();
        row("χ² tail, df 10 (statrs sf)", per(&|x| math::special::chi_squared_tail(10.0, x)), Some(per(&|x| c.sf(x))));
    }
    let zs: Vec<f64> = (0..1000).map(|i| -8.0 + i as f64 * 0.016).collect();
    let per_z = |f: &dyn Fn(f64) -> f64| best(5, 20, || for &z in &zs { black_box(f(black_box(z))); }) / zs.len() as f64;
    let libm_phi = per_z(&|z| 0.5 * libm::erfc(-z / std::f64::consts::SQRT_2));
    row("Φ: math::special::normal_cdf (libm erfc)", per_z(&math::special::normal_cdf), Some(libm_phi));
    row("Φ: stats::fisher::two_sided (libm erfc)", per_z(&stats::fisher::two_sided), Some(libm_phi));
    row("Φ: stats::discriminant::normal_upper_tail (libm erfc)", per_z(&stats::discriminant::normal_upper_tail), Some(libm_phi));
    row("Φ: statrs erfc (libm erfc)", per_z(&|z| 0.5 * statrs::function::erf::erfc(-z / std::f64::consts::SQRT_2)), Some(libm_phi));
    let rs: Vec<f64> = (0..1000).map(|i| -0.999 + i as f64 * 0.002).collect();
    let per_r = |f: &dyn Fn(f64) -> f64| best(5, 50, || for &r in &rs { black_box(f(black_box(r))); }) / rs.len() as f64;
    row("Fisher's z (f64::atanh)", per_r(&stats::fisher::z), Some(per_r(&f64::atanh)));
    {
        let (rho, n) = (0.75, 27.0);
        let ours = best(5, 200, || { black_box(stats::fisher::density(black_box(0.875), rho, n)); });
        let theirs = best(5, 200, || {
            let (a, m) = (rho * 0.875, n - 1.0);
            let g = |t: f64| (-m * ((t.cosh() - a) / (1.0 - a)).ln()).exp();
            black_box(quadrature::integrate(g, 0.0, 40.0, 1e-15).integral);
        });
        row("Fisher's density of r, n 27 (tanh-sinh)", ours, Some(theirs));
    }

    // Quadrature.
    {
        let ours = best(5, 200, || { black_box(series::nonsense::curve_frequency(1.0, black_box(2.0), 1.0, -1.0, 1.0)); });
        let theirs = best(5, 200, || { black_box(quadrature::integrate(|x: f64| (1.0 - x * x).max(0.0).powf(black_box(2.0)), -1.0, 1.0, 1e-14).integral); });
        row("∫(1 − x²)^m: Simpson ×2000 (tanh-sinh, 1e-14)", ours, Some(theirs));
        let f = |p: Vec3| (p.x + p.y + p.z).exp();
        let ours = best(3, 2, || { black_box(math::calculus::volume_integral(&f, Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0), 64)); });
        let de = |g: &dyn Fn(f64) -> f64| quadrature::integrate(g, 0.0, 1.0, 1e-12).integral;
        let theirs = best(3, 2, || { black_box(de(&|x| de(&|y| de(&|z| (x + y + z).exp())))); });
        row("∭ over a cube: midpoint 64³ (nested tanh-sinh)", ours, Some(theirs));
    }

    // Fields: ours only.
    {
        let grid = math::lattice::Grid { min: Vec3::new(-1.0, -1.0, -1.0), max: Vec3::new(1.0, 1.0, 1.0), n: [32, 32, 32] };
        let points = grid.points();
        let f = |p: Vec3| (p.x * p.y).sin() + p.z * p.z * p.x;
        let a = |p: Vec3| Vec3::new(p.y * p.z.sin(), p.x * p.x * p.z, (p.x * p.y).cos());
        let h = math::calculus::H;
        row("gradient on a 32³ grid", best(3, 3, || for &p in &points { black_box(math::calculus::gradient(&f, p, h)); }), None);
        row("curl on a 32³ grid", best(3, 3, || for &p in &points { black_box(math::calculus::curl(&a, p, h)); }), None);
        row("Laplacian on a 32³ grid", best(3, 3, || for &p in &points { black_box(math::calculus::laplacian(&f, p, 1e-3)); }), None);
        let v = |p: Vec3| Vec3::new(-p.y, p.x, 0.0);
        row("RK4 streamline, 1000 steps", best(5, 50, || { black_box(math::ode::streamline(&v, Vec3::X, 0.006, 1000, None)); }), None);
    }

    // Random numbers: per number.
    {
        const N: usize = 1_000_000;
        let mut ours = math::random::SplitMix64(1);
        let mut theirs = SplitMix64::seed_from_u64(1);
        let mut xo = Xoshiro256PlusPlus::seed_from_u64(1);
        let o = best(5, 1, || for _ in 0..N { black_box(ours.next()); }) / N as f64;
        let t = best(5, 1, || for _ in 0..N { black_box(theirs.next_u64()); }) / N as f64;
        let x = best(5, 1, || for _ in 0..N { black_box(xo.next_u64()); }) / N as f64;
        row("SplitMix64, 64 bits (rand_xoshiro's)", o, Some(t));
        row("SplitMix64, 64 bits (xoshiro256++)", o, Some(x));
        let o = best(5, 1, || for _ in 0..N { black_box(ours.normal()); }) / N as f64;
        let t = best(5, 1, || for _ in 0..N { let z: f64 = StandardNormal.sample(&mut xo); black_box(z); }) / N as f64;
        row("normal deviate: Box–Muller (ziggurat, xoshiro256++)", o, Some(t));
    }
}

//! The correlation coefficient in small samples, after R. A. Fisher:
//! "Frequency Distribution of the Values of the Correlation Coefficient in
//! Samples from an Indefinitely Large Population", Biometrika 10 (1915),
//! 507–521, and "On the 'Probable Error' of a Coefficient of Correlation
//! Deduced from a Small Sample", Metron 1 (1921), 3–32.
//!
//! His notation: n the number of pairs, r the correlation of the sample, ρ
//! that of the population. 1915: θ with cos θ = −ρr, t = r/√(1 − r²) and
//! τ = ρ/√(1 − ρ²) (§10), ρ = sin α. 1921: the transformation (V),
//! ρ = tanh ζ, r = tanh z; for correlations within classes of s, φ with
//! tanh φ = (s − 2)/s (VII). He writes a vinculum where we write
//! parentheses: his "2n−1" with a bar over n−1 is 2(n − 1). The probable
//! error is 0.67449 standard errors, as he prints it.
//!
//! The functions are his formulae; the README gives the papers' argument
//! and the tests reproduce their printed figures (data/fisher_1915.tsv,
//! data/fisher_1921.tsv), then check the formulae against the exact
//! distribution and by simulation (ours, marked).

/// The probable error as a multiple of the standard error, as Fisher
/// prints it (1921, p. 11: "the formula 0.67449 (1 − r²)/√(n−1)").
pub const PROBABLE_ERROR: f64 = 0.67449;

/// (V), 1921 p. 7: z with r = tanh z, z = ½ log((1 + r)/(1 − r)) (Table I,
/// p. 26: "z = tanh⁻¹ r = ½ (log 1+r − log 1−r)").
pub fn z(r: f64) -> f64 { 0.5 * ((1.0 + r) / (1.0 - r)).ln() }

/// (V) the other way: r = tanh z (and ρ = tanh ζ).
pub fn r(z: f64) -> f64 { z.tanh() }

/// 1921 §3, p. 14: the standard error of z for n pairs, 1/√(n − 3) (its
/// probable error "may be obtained from the same table as before entered
/// with the value n − 3"; Explanation of Diagrams, p. 31, "the formula
/// 1/√(n−3)").
pub fn standard_error(n: f64) -> f64 { 1.0 / (n - 3.0).sqrt() }

/// 1921 §3, p. 13: the correction to z for the bias of the method of
/// calculation, −r/(2(n − 1)), "required to bring the mean of the z curve
/// into agreement with the population value" (Ex. III, p. 15: −0.0125 for
/// r = 0.6, n = 25).
pub fn correction(r: f64, n: f64) -> f64 { -r / (2.0 * (n - 1.0)) }

/// Ours: the interval for ρ from r and n, tanh(z ∓ k/√(n − 3)), k standard
/// errors wide on either side (1.959964 for 95% if z were exactly normal;
/// Fisher's quartiles are k = PROBABLE_ERROR, about z corrected for bias).
/// None outside −1 < r < 1 or for n ≤ 3.
pub fn interval(r: f64, n: f64, k: f64) -> Option<(f64, f64)> {
    if !(r > -1.0 && r < 1.0) || n <= 3.0 { return None }
    let (z, e) = (z(r), k * standard_error(n));
    Some(((z - e).tanh(), (z + e).tanh()))
}

/// The exact density of r in samples of n pairs from a normal population
/// with correlation ρ, as Fisher writes it in 1921 §3, p. 12 (from 1915
/// (II) and p. 516):
///
///   df = (n − 2)/π (1 − ρ²)^((n−1)/2) (1 − r²)^((n−4)/2)
///          ∫₀^∞ dt / (cosh t − ρr)^(n−1) · dr
///
/// The integral by quadrature (u = e^(−t) maps it to [0, 1]). n ≥ 3, |ρ| < 1.
pub fn density(r: f64, rho: f64, n: f64) -> f64 {
    if !(r > -1.0 && r < 1.0) { return 0.0 }
    (n - 2.0) / std::f64::consts::PI
        * (1.0 - rho * rho).powf((n - 1.0) / 2.0)
        * (1.0 - r * r).powf((n - 4.0) / 2.0)
        * cosh_integral(rho * r, n - 1.0)
}

/// ∫₀^∞ dt / (cosh t − a)^m for |a| < 1, as 2^m ∫₀¹ u^(m−1) du / (1 − 2au +
/// u²)^m (u = e^(−t)), by Gauss–Legendre quadrature. The integrand peaks at
/// u = a (for a > 0), with width about √((1 − a²)/m): panels on either side
/// of the peak, narrow enough to resolve it.
fn cosh_integral(a: f64, m: f64) -> f64 {
    let f = |u: f64| if u <= 0.0 { if m > 1.0 { 0.0 } else { 1.0 } } else {
        // In logs: (1 − 2au + u²)^m underflows for large m near a = 1.
        (m * std::f64::consts::LN_2 + (m - 1.0) * u.ln() - m * (1.0 - 2.0 * a * u + u * u).ln()).exp()
    };
    let peak = a.clamp(0.0, 1.0 - 1e-12);
    let width = ((1.0 - a * a) / m).sqrt().max(1e-6);
    let panels = |length: f64| ((3.0 * length / width).ceil() as usize).clamp(2, 400);
    gauss(&f, 0.0, peak, panels(peak)) + gauss(&f, peak, 1.0, panels(1.0 - peak))
}

/// ∫ₐᵇ f by `panels` equal panels of 16-point Gauss–Legendre.
pub(crate) fn gauss(f: &dyn Fn(f64) -> f64, a: f64, b: f64, panels: usize) -> f64 {
    if b <= a { return 0.0 }
    let (x, w) = legendre_16();
    let h = (b - a) / panels as f64;
    (0..panels).map(|i| {
        let mid = a + (i as f64 + 0.5) * h;
        x.iter().zip(w).map(|(x, w)| w * f(mid + 0.5 * h * x)).sum::<f64>() * 0.5 * h
    }).sum()
}

/// The 16 nodes and weights of Gauss–Legendre on [−1, 1], by Newton's
/// method on the Legendre polynomial P16, once.
fn legendre_16() -> &'static ([f64; 16], [f64; 16]) {
    static NODES: std::sync::OnceLock<([f64; 16], [f64; 16])> = std::sync::OnceLock::new();
    NODES.get_or_init(|| {
        const K: usize = 16;
        let (mut x, mut w) = ([0.0; K], [0.0; K]);
        for i in 0..K {
            let mut t = (std::f64::consts::PI * (i as f64 + 0.75) / (K as f64 + 0.5)).cos();
            loop {
                // P_K(t) and its derivative by the three-term recurrence.
                let (mut p0, mut p1) = (1.0, t);
                for k in 2..=K {
                    let p2 = ((2 * k - 1) as f64 * t * p1 - (k - 1) as f64 * p0) / k as f64;
                    p0 = p1;
                    p1 = p2;
                }
                let dp = K as f64 * (t * p1 - p0) / (t * t - 1.0);
                let step = p1 / dp;
                t -= step;
                if step.abs() < 1e-15 {
                    x[i] = t;
                    w[i] = 2.0 / ((1.0 - t * t) * dp * dp);
                    break;
                }
            }
        }
        (x, w)
    })
}

/// ∫ g(r) df over −1 < r < 1 for n pairs, by quadrature in z = tanh⁻¹ r,
/// where the density is smooth (dr = sech² z dz); the range is wide
/// enough for t = r/√(1 − r²) to the fourth power where its moment exists.
pub fn expectation(g: &dyn Fn(f64) -> f64, rho: f64, n: f64) -> f64 {
    let f = |z: f64| {
        let (r, c) = (z.tanh(), z.cosh());
        let d = density(r, rho, n);
        if d == 0.0 { 0.0 } else { g(r) * d / (c * c) }
    };
    let (centre, half) = (z(rho), 3.0 + 40.0 / (n - 3.0).sqrt());
    gauss(&f, centre - half, centre + half, 240)
}

/// P(lo < r < hi) for n pairs, from the exact density.
pub fn probability(lo: f64, hi: f64, rho: f64, n: f64) -> f64 {
    let f = |z: f64| { let c = z.cosh(); density(z.tanh(), rho, n) / (c * c) };
    let (a, b) = (if lo <= -1.0 { -40.0 } else { z(lo) }, if hi >= 1.0 { 40.0 } else { z(hi) });
    gauss(&f, a, b, ((b - a) * 8.0).ceil() as usize)
}

/// 1915 p. 517, formula III: the mean of r when n = 4, exactly,
/// r̄ = (2/π)(α + cot α − α cot² α), ρ = sin α.
pub fn mean_four(rho: f64) -> f64 {
    let a = rho.asin();
    let c = 1.0 / a.tan();
    2.0 / std::f64::consts::PI * (a + c - a * c * c)
}

/// 1915 p. 516, Soper's first approximation to the mean of r (I):
/// r̄ = ρ[1 − (1 − ρ²)/(2n) {1 + 3/(4n) (1 + 3ρ²)}].
pub fn soper_i(rho: f64, n: f64) -> f64 {
    rho * (1.0 - (1.0 - rho * rho) / (2.0 * n) * (1.0 + 3.0 / (4.0 * n) * (1.0 + 3.0 * rho * rho)))
}

/// 1915 p. 516, Soper's second approximation (II):
/// r̄ = ρ[1 − (1 − ρ²)/(2(n − 1)) {1 − 1/(4(n − 1)) (1 − 9ρ²)}].
pub fn soper_ii(rho: f64, n: f64) -> f64 {
    rho * (1.0 - (1.0 - rho * rho) / (2.0 * (n - 1.0)) * (1.0 - 1.0 / (4.0 * (n - 1.0)) * (1.0 - 9.0 * rho * rho)))
}

/// 1915 p. 518: the mean of t = r/√(1 − r²), t̄ = (n − 2)/(n − 3) τ.
pub fn t_mean(tau: f64, n: f64) -> f64 { (n - 2.0) / (n - 3.0) * tau }

/// 1915 p. 518: σ² = 1/(n − 4) {1 + τ² + (n − 2)/(n − 3)² τ²}, the
/// variance of t.
pub fn t_variance(tau: f64, n: f64) -> f64 {
    let t2 = tau * tau;
    (1.0 + t2 + (n - 2.0) / (n - 3.0).powi(2) * t2) / (n - 4.0)
}

/// 1915 p. 518: √β1 σ³ = (n − 2)τ/((n − 3)(n − 4)(n − 5)) {3(1 + τ²) +
/// 2τ²(n − 1)/(n − 3)²}, the third moment of t about its mean.
pub fn t_third(tau: f64, n: f64) -> f64 {
    let t2 = tau * tau;
    (n - 2.0) * tau / ((n - 3.0) * (n - 4.0) * (n - 5.0)) * (3.0 * (1.0 + t2) + 2.0 * t2 * (n - 1.0) / (n - 3.0).powi(2))
}

/// 1915 p. 519, as printed: β2 σ⁴ = 3/((n − 4)(n − 6)) {(1 + τ²)² +
/// 6(n − 2)τ²/((n − 3)(n − 5)) (1 + τ²) + 6(n − 2)(3n² − 11n + 12)τ⁴/((n −
/// 3)⁴(n − 5))}, the fourth moment of t about its mean.
pub fn t_fourth(tau: f64, n: f64) -> f64 {
    let t2 = tau * tau;
    3.0 / ((n - 4.0) * (n - 6.0))
        * ((1.0 + t2).powi(2)
            + 6.0 * (n - 2.0) * t2 / ((n - 3.0) * (n - 5.0)) * (1.0 + t2)
            + 6.0 * (n - 2.0) * (3.0 * n * n - 11.0 * n + 12.0) * t2 * t2 / ((n - 3.0).powi(4) * (n - 5.0)))
}

/// 1915 p. 521: the first approximation to the most likely ρ for an
/// observed r, from r = ρ(1 + (1 − r²)/(2n)).
pub fn optimum(r: f64, n: f64) -> f64 { r / (1.0 + (1.0 - r * r) / (2.0 * n)) }

/// 1921 p. 13: the optimum ρ as the Cooperative Study (Soper, Young, Cave,
/// Lee and Pearson, 1916) gives it and Fisher quotes it,
/// ρ̂ = r − r(1 − r²)/(2(n − 1)) (1 − (1 − 5r²)/(4(n − 1))).
pub fn cooperative_optimum(r: f64, n: f64) -> f64 {
    r - r * (1.0 - r * r) / (2.0 * (n - 1.0)) * (1.0 - (1.0 - 5.0 * r * r) / (4.0 * (n - 1.0)))
}

/// 1921 §2, p. 11: for correlations within classes of 2 (n pairs, a common
/// mean and standard deviation), the correction to z, +1/(2(n − 1)), and
/// p. 10 the standard deviation of z, 1/√(n − 3/2).
pub fn intraclass_correction(n: f64) -> f64 { 1.0 / (2.0 * (n - 1.0)) }

/// 1921 §2, p. 10: 1/√(n − 3/2).
pub fn intraclass_standard_error(n: f64) -> f64 { 1.0 / (n - 1.5).sqrt() }

/// 1921 §2, p. 10: β2 = 3 + 2/(n − 1) + 1/(n − 1)² (to that order).
pub fn intraclass_beta2(n: f64) -> f64 { 3.0 + 2.0 / (n - 1.0) + 1.0 / (n - 1.0).powi(2) }

/// (VII), 1921 p. 18 and Table II: φ = tanh⁻¹((s − 2)/s), the centre of the
/// transformation for correlations within classes of s.
pub fn phi(s: f64) -> f64 { z((s - 2.0) / s) }

/// 1921 p. 21, the formula used in Ex. V–VIII: z − φ for an intraclass r
/// from classes of s, tanh(z − φ) = 1 − 2(s − 1)/s · (1 − r).
pub fn intraclass_z_minus_phi(r: f64, s: f64) -> f64 { z(1.0 - 2.0 * (s - 1.0) / s * (1.0 - r)) }

/// The inverse of `intraclass_z_minus_phi`: r = 1 − s(1 − tanh(z − φ))/(2(s − 1)).
pub fn intraclass_r(z_minus_phi: f64, s: f64) -> f64 { 1.0 - s * (1.0 - z_minus_phi.tanh()) / (2.0 * (s - 1.0)) }

/// 1921 p. 21: the weight of an intraclass observation on the scale of z,
/// 2(s − 1)n/s (its standard error 1/√weight).
pub fn intraclass_weight(s: f64, n: f64) -> f64 { 2.0 * (s - 1.0) * n / s }

/// The probability of a normal deviate beyond ±x standard deviations,
/// P = 2(1 − Φ(x)), as Fisher reads P from "the probability integral of the
/// normal curve" (1921, pp. 11–12, 23).
pub fn two_sided(x: f64) -> f64 { erfc(x.abs() / std::f64::consts::SQRT_2) }

/// The complementary error function: its power series below 3, a continued
/// fraction (Lentz) above; to about 1e-14, relative.
pub(crate) fn erfc(x: f64) -> f64 {
    if x < 0.0 { return 2.0 - erfc(-x) }
    if x < 3.0 {
        // erf x = 2/√π Σ (−1)^k x^(2k+1) / (k! (2k + 1))
        let (mut term, mut sum, x2) = (x, x, x * x);
        for k in 1..200 {
            term *= -x2 / k as f64;
            let add = term / (2 * k + 1) as f64;
            sum += add;
            if add.abs() < 1e-17 * sum.abs() { break }
        }
        return 1.0 - 2.0 / std::f64::consts::PI.sqrt() * sum;
    }
    // erfc x = e^(−x²)/√π · 1/(x + (1/2)/(x + 1/(x + (3/2)/(x + …))))
    let tiny = 1e-300;
    let mut f = x;
    let (mut c, mut d) = (x, 0.0);
    for k in 1..500 {
        let a = k as f64 / 2.0;
        d = x + a * d;
        d = if d.abs() < tiny { 1.0 / tiny } else { 1.0 / d };
        c = x + a / c;
        if c.abs() < tiny { c = tiny }
        let delta = c * d;
        f *= delta;
        if (delta - 1.0).abs() < 1e-16 { break }
    }
    (-x * x).exp() / std::f64::consts::PI.sqrt() / f
}

#[cfg(test)]
mod canon;

#[cfg(test)]
mod ours;

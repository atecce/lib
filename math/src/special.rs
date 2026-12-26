//! Special functions, numerically: the logarithm of the gamma function,
//! the beta function, and the regularized incomplete gamma function, with
//! the tail of the χ² distribution it gives; the normal tail, and Φ and
//! erfc from it.
//!
//! The methods are the textbook ones (Press, Teukolsky, Vetterling and
//! Flannery, *Numerical Recipes*, 3rd ed., 2007, §6.1–6.2): Lanczos'
//! approximation for ln Γ (g = 7, nine coefficients, good to about 15
//! digits), and for the incomplete gamma its power series below a + 1 and
//! Lentz's continued fraction above.

/// ln Γ(x), x > 0.
pub fn ln_gamma(x: f64) -> f64 {
    const G: f64 = 7.0;
    const C: [f64; 9] = [
        0.999_999_999_999_809_9, 676.520_368_121_885_1, -1_259.139_216_722_402_8,
        771.323_428_777_653_1, -176.615_029_162_140_6, 12.507_343_278_686_905,
        -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        // Reflection: Γ(x) Γ(1 − x) = π / sin πx.
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = C[0];
    let t = x + G + 0.5;
    for (i, c) in C.iter().enumerate().skip(1) { a += c / (x + i as f64) }
    0.5 * std::f64::consts::TAU.ln() + (x + 0.5) * t.ln() - t + a.ln()
}

/// Γ(x), x > 0.
pub fn gamma(x: f64) -> f64 { ln_gamma(x).exp() }

/// B(a, b) = Γ(a) Γ(b) / Γ(a + b).
pub fn beta(a: f64, b: f64) -> f64 { (ln_gamma(a) + ln_gamma(b) - ln_gamma(a + b)).exp() }

/// The regularized lower incomplete gamma function P(a, x) =
/// γ(a, x) / Γ(a), a > 0, x ≥ 0.
pub fn gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 { return 0.0 }
    if x < a + 1.0 {
        // Σ xⁿ / (a (a + 1) … (a + n)), times e^{−x} x^a / Γ(a).
        let (mut term, mut sum, mut n) = (1.0 / a, 1.0 / a, a);
        for _ in 0..1000 {
            n += 1.0;
            term *= x / n;
            sum += term;
            if term.abs() < sum.abs() * 1e-16 { break }
        }
        sum * (-x + a * x.ln() - ln_gamma(a)).exp()
    } else {
        1.0 - gamma_q_fraction(a, x)
    }
}

/// Q(a, x) = 1 − P(a, x) by Lentz's continued fraction, for x ≥ a + 1.
fn gamma_q_fraction(a: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..1000 {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY { d = TINY }
        c = b + an / c;
        if c.abs() < TINY { c = TINY }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 1e-16 { break }
    }
    (-x + a * x.ln() - ln_gamma(a)).exp() * h
}

/// The probability that χ² with `df` degrees of freedom exceeds `x`:
/// Q(df/2, x/2).
pub fn chi_squared_tail(df: f64, x: f64) -> f64 {
    if x <= 0.0 { return 1.0 }
    if x < df / 2.0 + 1.0 { 1.0 - gamma_p(df / 2.0, x / 2.0) } else { gamma_q_fraction(df / 2.0, x / 2.0) }
}

/// The upper tail of the standard normal distribution, P(Z > x): for
/// x ≥ 2 by Laplace's continued fraction, φ(x) / (x + 1/(x + 2/(x + 3/(x +
/// …)))), summed from 200 terms down (to double precision there); below 2
/// by the power series of erf. For x < 0, 1 − P(Z > −x). It is lib's one
/// normal tail: Φ, erfc and the two-sided P below are all this, so the far
/// tails keep their relative accuracy (about 2e-15 against 90-digit
/// references at Φ(−10) ≈ 7.6e-24, math/bench), where ½ − ½ P(½, z²/2)
/// would cancel to nothing.
pub fn normal_upper_tail(x: f64) -> f64 {
    if x < 0.0 { return 1.0 - normal_upper_tail(-x) }
    let phi = (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt();
    if x >= 2.0 {
        let mut f = x;
        for k in (1..=200).rev() { f = x + k as f64 / f }
        return phi / f;
    }
    // erf(t) = 2/√π Σ (−1)^n t^(2n+1) / (n! (2n+1)), t = x/√2.
    let t = x / std::f64::consts::SQRT_2;
    let (mut term, mut sum) = (t, t);
    for n in 1..60 {
        term *= -t * t / n as f64;
        sum += term / (2 * n + 1) as f64;
    }
    0.5 * (1.0 - 2.0 / std::f64::consts::PI.sqrt() * sum)
}

/// The standard normal distribution function Φ(z) = P(Z > −z).
pub fn normal_cdf(z: f64) -> f64 { normal_upper_tail(-z) }

/// The complementary error function, erfc x = 2 P(Z > x√2).
pub fn erfc(x: f64) -> f64 { 2.0 * normal_upper_tail(x * std::f64::consts::SQRT_2) }

/// The two-sided normal probability P(|Z| > |x|) = 2 P(Z > |x|).
pub fn normal_two_sided(x: f64) -> f64 { 2.0 * normal_upper_tail(x.abs()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_at_known_points() {
        assert!((gamma(5.0) - 24.0).abs() < 1e-10);
        assert!((gamma(0.5) - std::f64::consts::PI.sqrt()).abs() < 1e-12);
        // Γ(4.5) = 3.5 · 2.5 · 1.5 · 0.5 · √π.
        assert!((gamma(4.5) - 3.5 * 2.5 * 1.5 * 0.5 * std::f64::consts::PI.sqrt()).abs() < 1e-10);
        assert!((beta(2.0, 3.0) - 1.0 / 12.0).abs() < 1e-14);
    }

    #[test]
    fn chi_squared_tail_at_known_points() {
        // With 2 degrees of freedom the tail is e^{−x/2}.
        for x in [0.5, 3.0, 12.0] { assert!((chi_squared_tail(2.0, x) - (-x / 2.0).exp()).abs() < 1e-12) }
        // The 5% points of χ² with 1 and 10 degrees of freedom.
        assert!((chi_squared_tail(1.0, 3.841_458_820_694_124) - 0.05).abs() < 1e-9);
        assert!((chi_squared_tail(10.0, 18.307_038_053_275_146) - 0.05).abs() < 1e-9);
    }

    #[test]
    fn normal_cdf_at_known_points() {
        assert!((normal_cdf(0.0) - 0.5).abs() < 1e-15);
        assert!((normal_cdf(1.959_963_984_540_054) - 0.975).abs() < 1e-12);
        assert!((normal_cdf(-1.0) - 0.158_655_253_931_457_05).abs() < 1e-12);
        // The lower tail keeps its relative accuracy where ½ − ½P would
        // cancel: Φ(−8) and Φ(−10).
        assert!((normal_cdf(-8.0) / 6.220_960_574_271_785e-16 - 1.0).abs() < 1e-12);
        assert!((normal_cdf(-10.0) / 7.619_853_024_160_527e-24 - 1.0).abs() < 1e-12);
        assert!((erfc(1.0) - 0.157_299_207_050_285_13).abs() < 1e-15);
        assert!((normal_two_sided(-1.959_963_984_540_054) - 0.05).abs() < 1e-14);
    }
}

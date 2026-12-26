//! Spurious correlation of indices (ratios), after Karl Pearson, "On a Form
//! of Spurious Correlation which may arise when Indices are used in the
//! Measurement of Organs", Proc. Roy. Soc. London 60 (1897), 489–498: two
//! ratios that share a variable correlate even when the variables
//! themselves don't.
//!
//! His formulae come first, numbered and in his notation: m the means, σ
//! the standard deviations, v = σ/m the coefficients of variation (as
//! fractions here; he prints them as percentages, which cancel in (iv)–(vi)),
//! r the correlations of the absolute measurements, i, Σ and V the mean,
//! standard deviation and coefficient of variation of an index. All are
//! first order: he neglects "quantities of the third order in ε/m" (p. 492),
//! so they're good for small v and worse as v grows. The README derives them
//! again by the delta method, and gives Kronmal's (1993) remedy; the tests
//! reproduce his printed figures (data/pearson_1897.tsv) and then check the
//! formulae by simulation.

/// (i), p. 492: the mean of the index x1/x3, i13 = (m1/m3)(1 + v3² − r13 v1
/// v3). Not m1/m3: the mean of an index isn't the ratio of the means.
pub fn index_mean(m1: f64, m3: f64, v1: f64, v3: f64, r13: f64) -> f64 {
    m1 / m3 * (1.0 + v3 * v3 - r13 * v1 * v3)
}

/// (iii), p. 492, divided by i13: the coefficient of variation of the index
/// x1/x3, V13 = Σ13 / i13 = √(v1² + v3² − 2 r13 v1 v3).
pub fn index_variation(v1: f64, v3: f64, r13: f64) -> f64 {
    (v1 * v1 + v3 * v3 - 2.0 * r13 * v1 * v3).sqrt()
}

/// (iv), p. 493: the correlation of the indices x1/x3 and x2/x4, from the
/// four coefficients of variation `v` (v1, v2, v3, v4) and the correlations
/// `r` (symmetric, r[i][j] = r_(i+1)(j+1); the diagonal is not read):
///
///   ρ = (r12 v1 v2 − r14 v1 v4 − r23 v2 v3 + r34 v3 v4)
///       / (√(v1² + v3² − 2 r13 v1 v3) √(v2² + v4² − 2 r24 v2 v4))
pub fn pearson_1897_iv(v: [f64; 4], r: [[f64; 4]; 4]) -> f64 {
    let [v1, v2, v3, v4] = v;
    (r[0][1] * v1 * v2 - r[0][3] * v1 * v4 - r[1][2] * v2 * v3 + r[2][3] * v3 * v4)
        / (index_variation(v1, v3, r[0][2]) * index_variation(v2, v4, r[1][3]))
}

/// (v), p. 493: (iv) with the third and fourth organs the same (r34 = 1,
/// v3 = v4), the correlation of x1/x3 with x2/x3, two indices with the same
/// denominator:
///
///   ρ = (r12 v1 v2 − r13 v1 v3 − r23 v2 v3 + v3²)
///       / (√(v1² + v3² − 2 r13 v1 v3) √(v2² + v3² − 2 r23 v2 v3))
///
/// With r12 = r13 = r23 = 0 it is (vi), the spurious correlation,
/// ρ0 = v3² / (√(v1² + v3²) √(v2² + v3²)): 0·5 when the three coefficients
/// of variation are equal (p. 494).
pub fn pearson_1897(v1: f64, v2: f64, v3: f64, r12: f64, r13: f64, r23: f64) -> f64 {
    pearson_1897_iv([v1, v2, v3, v3], [
        [1.0, r12, r13, r13],
        [r12, 1.0, r23, r23],
        [r13, r23, 1.0, 1.0],
        [r13, r23, 1.0, 1.0],
    ])
}

/// (iv) for x1/x2 with x2/x3, x2 the first index's denominator and the
/// second's numerator (not a case the paper works; ours):
///
///   ρ = (r12 v1 v2 − r13 v1 v3 + r23 v2 v3 − v2²)
///       / (√(v1² + v2² − 2 r12 v1 v2) √(v2² + v3² − 2 r23 v2 v3))
///
/// With x1, x2, x3 uncorrelated, −v2² / √((v1² + v2²)(v2² + v3²)): negative
/// by construction.
pub fn pearson_1897_chain(v1: f64, v2: f64, v3: f64, r12: f64, r13: f64, r23: f64) -> f64 {
    // In (iv)'s numbering the organs are x1, x2 (numerators), x2, x3
    // (denominators).
    pearson_1897_iv([v1, v2, v2, v3], [
        [1.0, r12, r12, r13],
        [r12, 1.0, 1.0, r23],
        [r12, 1.0, 1.0, r23],
        [r13, r23, r23, 1.0],
    ])
}

/// The correlation of two variables a and b from the coefficients of
/// variation of a, b and their ratio a/b, by (iii) solved for r:
/// r = (va² + vb² − Vab²)/(2 va vb). Pearson deduces the skulls' r's this
/// way and ρ itself, as (V13² + V23² − V12²)/(2 V13 V23), the indices' own
/// ratio being (x1/x3)/(x2/x3) = x1/x2 (p. 495).
pub fn correlation_from_variations(va: f64, vb: f64, vab: f64) -> f64 {
    (va * va + vb * vb - vab * vab) / (2.0 * va * vb)
}

/// The paper as printed: each figure the tests use, from
/// data/pearson_1897.tsv, checked against its quote, then recomputed from
/// his own printed inputs. Where ours differs from his, the test asserts the
/// difference and the table's note says it; his figure stays as printed.
#[cfg(test)]
mod canon {
    use super::*;
    use std::collections::HashMap;

    const TABLE: &str = include_str!("../data/pearson_1897.tsv");
    const DOCUMENTS: &str = include_str!("../data/documents.tsv");

    struct Figure { value: f64, printed: String, quote: String, note: String }

    fn figures() -> HashMap<(String, String), Figure> {
        TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "{l}");
            ((f[0].to_string(), f[1].to_string()), Figure {
                value: f[2].parse().unwrap(),
                printed: f[2].to_string(),
                quote: f[5].to_string(),
                note: f[6].to_string(),
            })
        }).collect()
    }

    /// His figure, as printed.
    fn his(t: &HashMap<(String, String), Figure>, series: &str, figure: &str) -> f64 {
        t[&(series.to_string(), figure.to_string())].value
    }

    /// Ours beside his: agreeing to his last printed digit (half a unit of
    /// it, plus a little for his inputs' own rounding), or not, and then the
    /// row must carry a note.
    fn beside(t: &HashMap<(String, String), Figure>, series: &str, figure: &str, ours: f64) -> bool {
        let f = &t[&(series.to_string(), figure.to_string())];
        let decimals = f.printed.split('.').nth(1).map_or(0, str::len) as i32;
        let agrees = (ours - f.value).abs() <= 1.5 * 0.5 * 10f64.powi(-decimals);
        eprintln!("{series} {figure}: printed {}, recomputed {ours:.6}{}", f.printed,
            if agrees { String::new() } else { format!("  DIFFERS by {:+.4}: {}", ours - f.value, f.note) });
        assert!(agrees || !f.note.is_empty(), "{series} {figure}: no note for a difference");
        agrees
    }

    #[test]
    fn every_figure_is_in_its_quote() {
        assert!(DOCUMENTS.lines().any(|l| l.starts_with("pearson-1897\t")));
        let t = figures();
        assert_eq!(t.len(), 70);
        for ((series, figure), f) in &t {
            // As printed: a raised decimal point, a typographic minus.
            let as_printed = f.printed.replace('.', "·").replace('-', "−");
            assert!(f.quote.contains(&as_printed), "{series} {figure}: {as_printed} not in {}", f.quote);
        }
    }

    #[test]
    fn his_conclusions_as_printed() {
        let t = figures();
        assert_eq!(his(&t, "equal-cvs", "rho0"), 0.5);
        assert_eq!((his(&t, "skull", "rho"), his(&t, "skull", "rho0")), (0.4857, 0.4008));
        assert_eq!((his(&t, "aino-male", "rho"), his(&t, "aino-male", "rho0")), (0.5644, 0.4557));
        assert_eq!((his(&t, "aino-female", "rho"), his(&t, "aino-female", "rho0")), (0.6006, 0.3904));
        // (vi) with equal coefficients of variation, at any common value.
        for v in [0.01, 0.0324, 0.05] {
            assert!((pearson_1897(v, v, v, 0.0, 0.0, 0.0) - his(&t, "equal-cvs", "rho0")).abs() < 1e-12);
        }
    }

    /// Example (c), p. 495: Ranke's 100 skulls; 1 breadth, 2 height,
    /// 3 length; indices B/L (13), H/L (23), H/B (21).
    #[test]
    fn skulls_recomputed() {
        let t = figures();
        let h = |f: &str| his(&t, "skull", f);
        // v = 100 σ/m: v2 and v3 to his last digit, v1 one unit off in it.
        for k in ["1", "2", "3"] {
            let v = 100.0 * h(&format!("sigma{k}")) / h(&format!("m{k}"));
            assert!(beside(&t, "skull", &format!("v{k}"), v) || (v - h(&format!("v{k}"))).abs() < 1.5e-4);
        }
        let (v1, v2, v3) = (h("v1") / 100.0, h("v2") / 100.0, h("v3") / 100.0);
        let (vv13, vv23, vv21) = (h("V13") / 100.0, h("V23") / 100.0, h("V21") / 100.0);
        // Σ = i V: the index rows are consistent.
        for k in ["13", "23", "21"] {
            assert!(beside(&t, "skull", &format!("Sigma{k}"), h(&format!("i{k}")) * h(&format!("V{k}")) / 100.0));
        }
        // The r's, deduced from the V's as he says. r13 and r23 agree (r13
        // only with 2v1v3 in the denominator, not his printed 2v2v3).
        assert!(beside(&t, "skull", "r13", correlation_from_variations(v1, v3, vv13)));
        let as_printed = (v1 * v1 + v3 * v3 - vv13 * vv13) / (2.0 * v2 * v3);
        assert!(!beside(&t, "skull", "r13", as_printed) && (as_printed - 0.3168).abs() < 5e-5);
        assert!(beside(&t, "skull", "r23", correlation_from_variations(v2, v3, vv23)));
        // r21 doesn't: his V21 gives 0.1979, he printed 0.1243.
        let r21 = correlation_from_variations(v2, v1, vv21);
        assert!(!beside(&t, "skull", "r21", r21) && (r21 - 0.1979).abs() < 5e-5);
        // (iii) back again: his r13 gives his V13.
        assert!((100.0 * index_variation(v1, v3, h("r13")) - h("V13")).abs() < 5e-5);
        // ρ from the V's, his first route, agrees (V21 for his V12, the
        // same to first order: H/B against B/H).
        let rho_v = correlation_from_variations(vv13, vv23, vv21);
        assert!(beside(&t, "skull", "rho", rho_v));
        // His second route, (v) with his printed r's, doesn't: 0.4380, the
        // printed r21 the difference.
        let rho_iv = pearson_1897(v1, v2, v3, h("r21"), h("r13"), h("r23"));
        assert!(!beside(&t, "skull", "rho", rho_iv) && (rho_iv - 0.4380).abs() < 5e-5);
        // With r21 as his V21 gives it (ours, not his figure), (v) gives
        // his printed ρ: his ρ is consistent with his V21, not his r21.
        let rho_iv_v21 = pearson_1897(v1, v2, v3, r21, h("r13"), h("r23"));
        eprintln!("skull rho by (v) with r21 = {r21:.4}: {rho_iv_v21:.6}");
        assert!((rho_iv_v21 - h("rho")).abs() < 5e-5);
        // ρ0 by (vi): 0.4347, against his 0.4008.
        let rho0 = pearson_1897(v1, v2, v3, 0.0, 0.0, 0.0);
        assert!(!beside(&t, "skull", "rho0", rho0) && (rho0 - 0.4347).abs() < 5e-5);
        // (i): the mean B/L index from the means, against the measured 83·41.
        let i13 = 100.0 * index_mean(h("m1"), h("m3"), v1, v3, h("r13"));
        eprintln!("skull i13 by (i): {i13:.4}, printed {}", h("i13"));
        assert!((i13 - h("i13")).abs() < 0.05);
    }

    /// Example (d), pp. 496–497: Koganei's Aino skeletons; 1 femur, 2 tibia,
    /// 3 humerus; ρ for F/H with T/H.
    fn aino(series: &str, rho_iv: f64, rho0: f64) {
        let t = figures();
        let h = |f: &str| his(&t, series, f);
        for k in ["1", "2", "3"] {
            let v = 100.0 * h(&format!("sigma{k}")) / h(&format!("m{k}"));
            // To his last digit, or within 0.002 (percent) where his v came
            // from more digits of σ and m than he printed.
            if !beside(&t, series, &format!("v{k}"), v) { assert!((v - h(&format!("v{k}"))).abs() < 0.002) }
        }
        let (v1, v2, v3) = (h("v1") / 100.0, h("v2") / 100.0, h("v3") / 100.0);
        // ρ from his index V's (F/H, T/H and their ratio F/T): agrees.
        let rho_v = correlation_from_variations(h("V13") / 100.0, h("V23") / 100.0, h("V12") / 100.0);
        assert!(beside(&t, series, "rho", rho_v));
        // (v) from his v's and r's: near, not equal; his note (p. 496)
        // says why: the indices came from every available pair of bones,
        // the lengths from every available bone.
        let iv = pearson_1897(v1, v2, v3, h("r12"), h("r13"), h("r23"));
        eprintln!("{series} rho by (v) from printed v, r: {iv:.6} (printed {})", h("rho"));
        assert!((iv - rho_iv).abs() < 5e-5 && (iv - h("rho")).abs() < 0.025);
        // ρ0 by (vi): differs from his printed figure.
        let ours = pearson_1897(v1, v2, v3, 0.0, 0.0, 0.0);
        assert!(!beside(&t, series, "rho0", ours) && (ours - rho0).abs() < 5e-5);
    }

    #[test]
    fn aino_men_recomputed() { aino("aino-male", 0.5630, 0.4613) }

    #[test]
    fn aino_women_recomputed() { aino("aino-female", 0.6212, 0.4333) }
}

/// Ours, not the paper's: the formulae checked by simulation, the
/// numerator/denominator case, and Kronmal's remedy.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::correlation::pearson as correlation;
    use crate::regression::least_squares;

    /// SplitMix64 (Steele, Lea and Flood, 2014): a seeded, deterministic
    /// stream, so the simulations are the same on every run (stats::fisher's
    /// simulations use it too).
    pub(crate) struct SplitMix64(pub(crate) u64);

    impl SplitMix64 {
        pub(crate) fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        /// Uniform on (0, 1]: never 0, so its log is finite.
        pub(crate) fn uniform(&mut self) -> f64 { ((self.next() >> 11) as f64 + 1.0) / (1u64 << 53) as f64 }
        /// Standard normal, by Box–Muller (the cosine half).
        pub(crate) fn normal(&mut self) -> f64 {
            let (u1, u2) = (self.uniform(), self.uniform());
            (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
        }
    }

    const N: usize = 200_000;

    /// n independent draws, normal with mean 1 and coefficient of variation
    /// `cv` (positive in practice for cv ≤ 0.2: zero is 5 standard
    /// deviations away or more).
    fn normals(g: &mut SplitMix64, cv: f64) -> Vec<f64> { (0..N).map(|_| 1.0 + cv * g.normal()).collect() }

    /// n independent lognormal draws, exp(σz), with coefficient of variation
    /// `cv`: √(e^{σ²} − 1) = cv, so σ² = ln(1 + cv²).
    fn lognormals(g: &mut SplitMix64, cv: f64) -> Vec<f64> {
        let s = (1.0 + cv * cv).ln().sqrt();
        (0..N).map(|_| (s * g.normal()).exp()).collect()
    }

    fn ratio(a: &[f64], b: &[f64]) -> Vec<f64> { a.iter().zip(b).map(|(x, y)| x / y).collect() }

    // The sampling error of a correlation near r, from n = 200,000 pairs, is
    // about (1 − r²)/√n ≈ 0.002. The approximation's own error is larger:
    // it drops second-order terms, and with normal x's at CVs of 0.1 to 0.15
    // the samples sit 0.01 to 0.015 from it (its sign depends on the
    // distribution: lognormal x's land below it, see the last test). Hence
    // a tolerance of 0.02 for the normal draws.
    const TOLERANCE: f64 = 0.02;

    #[test]
    fn shared_denominator_equal_cvs_correlate_one_half() {
        let mut g = SplitMix64(1897);
        let (x1, x2, x3) = (normals(&mut g, 0.1), normals(&mut g, 0.1), normals(&mut g, 0.1));
        // The numerators themselves are uncorrelated.
        assert!(correlation(&x1, &x2).unwrap().abs() < 0.01);
        let r = correlation(&ratio(&x1, &x3), &ratio(&x2, &x3)).unwrap();
        let formula = pearson_1897(0.1, 0.1, 0.1, 0.0, 0.0, 0.0);
        eprintln!("equal CVs 0.1: sample {r:.4}, formula {formula:.4}");
        assert!((formula - 0.5).abs() < 1e-12);
        assert!((r - 0.5).abs() < TOLERANCE, "{r}");
    }

    #[test]
    fn shared_denominator_unequal_cvs() {
        let mut g = SplitMix64(1898);
        let (x1, x2, x3) = (normals(&mut g, 0.05), normals(&mut g, 0.15), normals(&mut g, 0.1));
        let r = correlation(&ratio(&x1, &x3), &ratio(&x2, &x3)).unwrap();
        let formula = pearson_1897(0.05, 0.15, 0.1, 0.0, 0.0, 0.0);
        eprintln!("CVs 0.05, 0.15, 0.1: sample {r:.4}, formula {formula:.4}");
        assert!((r - formula).abs() < TOLERANCE, "{r} against {formula}");
    }

    #[test]
    fn shared_denominator_correlated_numerators() {
        // x1 and x2 correlated (0.6) through a common part, x3 apart.
        let mut g = SplitMix64(1899);
        let (rho, cv1, cv2, cv3) = (0.6_f64, 0.1, 0.08, 0.12);
        let (mut x1, mut x2) = (Vec::with_capacity(N), Vec::with_capacity(N));
        for _ in 0..N {
            let (z, e) = (g.normal(), g.normal());
            x1.push(1.0 + cv1 * z);
            x2.push(1.0 + cv2 * (rho * z + (1.0 - rho * rho).sqrt() * e));
        }
        let x3 = normals(&mut g, cv3);
        let r = correlation(&ratio(&x1, &x3), &ratio(&x2, &x3)).unwrap();
        let formula = pearson_1897(cv1, cv2, cv3, rho, 0.0, 0.0);
        eprintln!("r12 0.6, CVs 0.1, 0.08, 0.12: sample {r:.4}, formula {formula:.4}");
        assert!((r - formula).abs() < TOLERANCE, "{r} against {formula}");
    }

    #[test]
    fn numerator_and_denominator_correlate_negatively() {
        let mut g = SplitMix64(1900);
        let (x1, x2, x3) = (normals(&mut g, 0.1), normals(&mut g, 0.1), normals(&mut g, 0.1));
        let r = correlation(&ratio(&x1, &x2), &ratio(&x2, &x3)).unwrap();
        let formula = pearson_1897_chain(0.1, 0.1, 0.1, 0.0, 0.0, 0.0);
        eprintln!("x1/x2 with x2/x3, CVs 0.1: sample {r:.4}, formula {formula:.4}");
        assert!((formula + 0.5).abs() < 1e-12);
        assert!(r < 0.0 && (r - formula).abs() < TOLERANCE, "{r}");
        // Unequal CVs: −v2² / √((v1² + v2²)(v2² + v3²)).
        let (x1, x2, x3) = (normals(&mut g, 0.15), normals(&mut g, 0.08), normals(&mut g, 0.05));
        let r = correlation(&ratio(&x1, &x2), &ratio(&x2, &x3)).unwrap();
        let formula = pearson_1897_chain(0.15, 0.08, 0.05, 0.0, 0.0, 0.0);
        let by_hand = -0.0064 / ((0.0225_f64 + 0.0064) * (0.0064 + 0.0025)).sqrt();
        eprintln!("x1/x2 with x2/x3, CVs 0.15, 0.08, 0.05: sample {r:.4}, formula {formula:.4}");
        assert!((formula - by_hand).abs() < 1e-12);
        assert!(r < 0.0 && (r - formula).abs() < TOLERANCE, "{r} against {formula}");
    }

    #[test]
    fn kronmal_the_shared_variable_as_its_own_regressor() {
        // In logs the ratios are differences, ln(x1/x3) = ln x1 − ln x3, and
        // with ln x3 among the regressors ln(x2/x3) explains nothing.
        let mut g = SplitMix64(1993);
        let (x1, x2, x3) = (normals(&mut g, 0.1), normals(&mut g, 0.1), normals(&mut g, 0.1));
        let y: Vec<f64> = x1.iter().zip(&x3).map(|(a, c)| (a / c).ln()).collect();
        let naive: Vec<Vec<f64>> = x2.iter().zip(&x3).map(|(b, c)| vec![1.0, (b / c).ln()]).collect();
        let full: Vec<Vec<f64>> = x2.iter().zip(&x3).map(|(b, c)| vec![1.0, (b / c).ln(), c.ln()]).collect();
        let n = least_squares(&naive, &y, 0.0).unwrap();
        let f = least_squares(&full, &y, 0.0).unwrap();
        eprintln!("Kronmal: naive slope {:.4} (t {:.1}); with ln x3: {:.4} (t {:.2}), ln x3 {:.4}",
            n.coefficients[1], n.t_stats[1], f.coefficients[1], f.t_stats[1], f.coefficients[2]);
        // Alone, the ratio's slope is about ½ and far from zero by its t.
        assert!((n.coefficients[1] - 0.5).abs() < 0.01 && n.t_stats[1] > 100.0);
        // With ln x3 in: near 0, and the shared variable takes −1.
        assert!(f.coefficients[1].abs() < 0.01 && f.t_stats[1].abs() < 3.0);
        assert!((f.coefficients[2] + 1.0).abs() < 0.01);
    }

    #[test]
    fn first_order_degrades_as_cvs_grow() {
        // Lognormal x's, so they stay positive at a CV of 0.5. For these the
        // ratios' correlation has a closed form: x1/x3 and x2/x3 are
        // lognormal with log-variance 2s² (s² = ln(1 + v²)) and
        // log-covariance s², so their correlation is
        // (e^{s²} − 1)/(e^{2s²} − 1) = 1/(e^{s²} + 1) = 1/(2 + v²),
        // while the first-order result is ½ at any v.
        let error = |seed: u64, cv: f64| {
            let mut g = SplitMix64(seed);
            let (x1, x2, x3) = (lognormals(&mut g, cv), lognormals(&mut g, cv), lognormals(&mut g, cv));
            let r = correlation(&ratio(&x1, &x3), &ratio(&x2, &x3)).unwrap();
            let exact = 1.0 / (2.0 + cv * cv);
            eprintln!("lognormal CV {cv}: sample {r:.4}, exact {exact:.4}, first order 0.5");
            assert!((r - exact).abs() < 0.01, "{r} against {exact}");
            (r - pearson_1897(cv, cv, cv, 0.0, 0.0, 0.0)).abs()
        };
        let (small, large) = (error(5, 0.05), error(50, 0.5));
        assert!(small < 0.01, "{small}");
        assert!(large > 0.04 && large > 5.0 * small, "{large} against {small}");
    }
}

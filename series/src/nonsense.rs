//! Nonsense-correlations between time-series, after G. Udny Yule, "Why do
//! we Sometimes get Nonsense-Correlations between Time-Series? A Study in
//! Sampling and the Nature of Time-Series", Journal of the Royal
//! Statistical Society 89 (1926), 1–63, his presidential address: short
//! samples of two series whose successive terms, and whose successive
//! differences, are correlated give correlations near +1 or −1 far more
//! often than near the correlation of the whole series.
//!
//! His results come first, in his terms and section by section: §II and
//! Appendix I, the correlation between simultaneous segments of two sine
//! curves (`harmonic_segment_correlation`, `harmonic_serial_correlation`);
//! §III, the deviations from a sample's mean in samples from a series with
//! random differences (a sum of random terms) and from one with random
//! second differences (a second sum), with their standard deviations,
//! correlations and regressions (`deviation_coefficients`, Tables II–VII);
//! §IV, the frequency-distributions of correlations he drew by experiment,
//! summarized as he summarized them (`grouped_moments`,
//! `limited_range_curve`, `chi_squared`). The tests reproduce his printed
//! figures (data/yule_1926.tsv), then simulate his experiment (ours,
//! marked).

use math::special::{beta, chi_squared_tail};

/// Appendix I, equations (2)–(4), p. 54: the correlation between
/// simultaneous values of y1 = sin 2πt/T and y2 = sin 2π(t + τ)/T over the
/// interval u ± h, "treating the observed values as continuous". Times are
/// in periods (T = 1): `u` the interval's centre, `h` its half-length, `tau`
/// the difference of phase.
///
///   M2 = (T/2πh) sin 2π(u + τ)/T sin 2πh/T                          (2)
///   Σ2² = σ2² + M2² = ½ − (T/8πh) cos 4π(u + τ)/T sin 4πh/T          (3)
///   p′ = ½ cos 2πτ/T − (T/8πh) cos 2π(2u + τ)/T sin 4πh/T           (4)
///
/// with M1, Σ1 from (2), (3) at τ = 0, and r = (p′ − M1 M2)/(σ1 σ2), "by
/// subtracting the product M1 M2" (p. 55).
pub fn harmonic_segment_correlation(u: f64, h: f64, tau: f64) -> f64 {
    use std::f64::consts::PI;
    let mean = |phase: f64| (2.0 * PI * phase).sin() * (2.0 * PI * h).sin() / (2.0 * PI * h);
    let square = |phase: f64| 0.5 - (4.0 * PI * phase).cos() * (4.0 * PI * h).sin() / (8.0 * PI * h);
    let (m1, m2) = (mean(u), mean(u + tau));
    let (s1, s2) = (square(u) - m1 * m1, square(u + tau) - m2 * m2);
    let p = 0.5 * (2.0 * PI * tau).cos() - (2.0 * PI * (2.0 * u + tau)).cos() * (4.0 * PI * h).sin() / (8.0 * PI * h);
    (p - m1 * m2) / (s1 * s2).sqrt()
}

/// Appendix I, equation (6), as §III uses it (p. 14): the serial
/// correlation r_k of a sine of period `period` terms, taken over whole
/// periods, between terms k apart: cos 2πk/T. With T = 360 years, r_k =
/// cos k°.
pub fn harmonic_serial_correlation(k: f64, period: f64) -> f64 { (std::f64::consts::TAU * k / period).cos() }

/// §III: the weights of n random terms a, b, c, … in each of the n terms
/// of their `order`th sum. Order 1 is his series with random differences,
/// a, a + b, a + b + c, … (p. 16); order 2 his series of which the second
/// differences are random, a, 2a + b, 3a + 2b + c, … (p. 19). Row t, column
/// j: the weight of the j-th random term in the t-th term of the sum.
pub fn sum_weights(order: u32, n: usize) -> Vec<Vec<f64>> {
    let mut w: Vec<Vec<f64>> = (0..n).map(|t| (0..n).map(|j| if j == t { 1.0 } else { 0.0 }).collect()).collect();
    for _ in 0..order {
        for t in 1..n {
            for j in 0..n { w[t][j] += w[t - 1][j] }
        }
    }
    w
}

/// Tables II and V: the coefficients of the random terms in the
/// deviations of each term of the sample from the mean of the sample, the
/// weights less their column means. (Table II leaves out the first random
/// term, a, whose coefficients in a first sum are all zero.)
pub fn deviation_coefficients(order: u32, n: usize) -> Vec<Vec<f64>> {
    let w = sum_weights(order, n);
    let means: Vec<f64> = (0..n).map(|j| w.iter().map(|row| row[j]).sum::<f64>() / n as f64).collect();
    w.iter().map(|row| row.iter().zip(&means).map(|(x, m)| x - m).collect()).collect()
}

/// The right-hand column of Tables II and V: "the square root of the sum of
/// the squares of the numerical coefficients", the standard deviation of
/// each deviation in units of the random terms' (p. 17).
pub fn deviation_sds(c: &[Vec<f64>]) -> Vec<f64> { c.iter().map(|row| row.iter().map(|x| x * x).sum::<f64>().sqrt()).collect() }

/// Tables III and VI: the correlations between the deviations, "the sum of
/// the products by the product of the s.d. coefficients" (pp. 17–18).
pub fn deviation_correlations(c: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let sd = deviation_sds(c);
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    c.iter().enumerate().map(|(s, a)| c.iter().enumerate().map(|(t, b)| dot(a, b) / (sd[s] * sd[t])).collect()).collect()
}

/// Tables IV and VII, the expectation columns: the regressions of every
/// deviation on deviation `k` (0-based), "the mean deviations of the
/// others" when term k is one unit above the mean of the sample (p. 18):
/// r σ_t / σ_k.
pub fn regressions_on(c: &[Vec<f64>], k: usize) -> Vec<f64> {
    let (sd, r) = (deviation_sds(c), deviation_correlations(c));
    (0..c.len()).map(|t| r[t][k] * sd[t] / sd[k]).collect()
}

/// The standard error of a correlation r from n independent observations,
/// (1 − r²)/√n, "the ordinary test" (p. 2).
pub fn standard_error(r: f64, n: f64) -> f64 { (1.0 - r * r) / n.sqrt() }

/// The mean and standard deviation of a grouped frequency-distribution,
/// each class at its mid-value: classes of width `width` from `lower` up,
/// with frequencies `f`.
pub fn grouped_moments(lower: f64, width: f64, f: &[f64]) -> (f64, f64) {
    let n: f64 = f.iter().sum();
    let x = |i: usize| lower + width * (i as f64 + 0.5);
    let mean = f.iter().enumerate().map(|(i, f)| f * x(i)).sum::<f64>() / n;
    let var = f.iter().enumerate().map(|(i, f)| f * (x(i) - mean).powi(2)).sum::<f64>() / n;
    (mean, var.sqrt())
}

/// "Professor Pearson's symmetrical limited range-curve" on −1 to +1 with
/// standard deviation `sigma` (pp. 32, 35), y = y0 (1 − x²)^m, its
/// ordinates scaled to `total` observations in classes of width `width`:
/// m from σ² = 1/(2m + 3), and y0 = total · width / B(½, m + 1), the
/// curve's area being total · width. Returns (y0, m).
pub fn limited_range_curve(total: f64, width: f64, sigma: f64) -> (f64, f64) {
    let m = (1.0 / (sigma * sigma) - 3.0) / 2.0;
    (total * width / beta(0.5, m + 1.0), m)
}

/// The frequency the curve y0 (1 − x²)^m gives between a and b, in
/// observations (its ordinates divided by the class width), by Simpson's
/// rule on 2000 strips.
///
/// Simpson's error is O(h⁴) only for an integrand whose fourth derivative
/// is bounded. When a class ends at ±1 and m is not a whole number,
/// (1 − x²)^m behaves there like (1 ∓ x)^m (a √ endpoint for m = ½), its
/// derivatives are unbounded, and the rule loses its order: about 5e-6
/// relative for m = ½ and 3/2 on 2000 strips, against 2.5e-13 for whole m
/// (math/bench). Kept as is: the figures it reproduces are the paper's,
/// printed to far fewer digits. A double-exponential (tanh-sinh) rule is
/// exact to rounding at such an endpoint.
pub fn curve_frequency(y0: f64, m: f64, width: f64, a: f64, b: f64) -> f64 {
    let n = 2000;
    let h = (b - a) / n as f64;
    let y = |x: f64| y0 * (1.0 - x * x).max(0.0).powf(m);
    let mut s = y(a) + y(b);
    for i in 1..n { s += y(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 } }
    s * h / 3.0 / width
}

/// Pearson's χ² of observed against expected frequencies, and its P as
/// Elderton's tables give it, from n′ the number of classes: the chance of
/// a χ² as large, with n′ − 1 degrees of freedom. Returns (χ², P).
pub fn chi_squared(observed: &[f64], expected: &[f64]) -> (f64, f64) {
    let chi: f64 = observed.iter().zip(expected).map(|(o, e)| (o - e).powi(2) / e).sum();
    (chi, chi_squared_tail(observed.len() as f64 - 1.0, chi))
}

/// χ² for two distributions over the same classes, "treated as forming a
/// two-row contingency table" (p. 33), with its P from n′ the number of
/// classes (n′ − 1 degrees of freedom, as for a fit). Returns (χ², P).
pub fn chi_squared_two_rows(a: &[f64], b: &[f64]) -> (f64, f64) {
    let (na, nb): (f64, f64) = (a.iter().sum(), b.iter().sum());
    let n = na + nb;
    let mut chi = 0.0;
    for (x, y) in a.iter().zip(b) {
        let col = x + y;
        let (ea, eb) = (col * na / n, col * nb / n);
        chi += (x - ea).powi(2) / ea + (y - eb).powi(2) / eb;
    }
    (chi, chi_squared_tail(a.len() as f64 - 1.0, chi))
}

/// The paper as printed: each figure the tests use, from
/// data/yule_1926.tsv, checked against its quote, then recomputed from his
/// own printed inputs. Where ours differs from his, the test asserts the
/// difference and the table's note says it; his figure stays as printed.
#[cfg(test)]
mod canon {
    use super::*;
    use math::special::normal_cdf;
    use std::collections::HashMap;

    const TABLE: &str = include_str!("../data/yule_1926.tsv");
    const DOCUMENTS: &str = include_str!("../data/documents.tsv");

    struct Figure { value: f64, printed: String, quote: String, note: String }

    type Figures = HashMap<(String, String), Figure>;

    fn figures() -> Figures {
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
    fn his(t: &Figures, series: &str, figure: &str) -> f64 {
        t.get(&(series.to_string(), figure.to_string())).unwrap_or_else(|| panic!("{series} {figure}")).value
    }

    /// Ours beside his: agreeing to his last printed digit (half a unit of
    /// it, plus a little for his inputs' own rounding), or not, and then the
    /// row must carry a note.
    fn beside(t: &Figures, series: &str, figure: &str, ours: f64) -> bool {
        let f = &t[&(series.to_string(), figure.to_string())];
        let decimals = f.printed.split('.').nth(1).map_or(0, str::len) as i32;
        let agrees = (ours - f.value).abs() <= 1.5 * 0.5 * 10f64.powi(-decimals);
        eprintln!("{series} {figure}: printed {}, recomputed {ours:.6}{}", f.printed,
            if agrees { String::new() } else { format!("  DIFFERS by {:+.4}: {}", ours - f.value, f.note) });
        assert!(agrees || !f.note.is_empty(), "{series} {figure}: no note for a difference");
        agrees
    }

    /// The classes of a frequency table, by lower limit, −1·0 to +0·9.
    fn lows() -> Vec<String> { (-10..10).map(|i| format!("{:.1}", i as f64 / 10.0)).collect() }

    /// One column of a frequency table, class by class.
    fn column(t: &Figures, table: &str, col: &str) -> Vec<f64> { lows().iter().map(|lo| his(t, table, &format!("{col}:{lo}"))).collect() }

    /// The classes below −0·7 and above +0·7 pooled, as he groups them for
    /// χ² (p. 33): 16 classes from 20.
    fn pooled_tails(f: &[f64]) -> Vec<f64> {
        let mut g = vec![f[..3].iter().sum()];
        g.extend_from_slice(&f[3..17]);
        g.push(f[17..].iter().sum());
        g
    }

    #[test]
    fn every_figure_is_in_its_quote() {
        assert!(DOCUMENTS.lines().any(|l| l.starts_with("yule-1926\t")));
        let t = figures();
        assert_eq!(t.len(), 528);
        for ((series, figure), f) in &t {
            // As printed: a raised decimal point, a typographic minus.
            let as_printed = f.printed.replace('.', "·").replace('-', "−");
            assert!(f.quote.contains(&as_printed) || f.note.starts_with("printed —"),
                "{series} {figure}: {as_printed} not in {}", f.quote);
        }
    }

    /// §I, pp. 2–4: Church of England marriages per 1,000 marriages against
    /// standardized mortality per 1,000 persons, 1866–1911. He prints only
    /// the graph and r; the ordinary tests are recomputed from r and n.
    #[test]
    fn section_i_the_ordinary_test() {
        let t = figures();
        let (r, n) = (his(&t, "section-i", "r"), his(&t, "section-i", "n"));
        assert_eq!((r, his(&t, "section-i", "fig1_r")), (0.9512, 0.9512));
        // 1866–1911 inclusive.
        assert_eq!(n, (1911 - 1866 + 1) as f64);
        assert!(beside(&t, "section-i", "se_r", standard_error(r, n)));
        assert!(beside(&t, "section-i", "se_zero", standard_error(0.0, n)));
        assert!(beside(&t, "section-i", "times", r / standard_error(0.0, n)));
    }

    /// §II, pp. 12–13, by Appendix I: two sines 60° apart, samples of 0·2 of
    /// the period, the sample's centre equally likely anywhere in the
    /// period.
    #[test]
    fn section_ii_sines_sixty_degrees_apart() {
        let t = figures();
        let (tau, h) = (1.0 / 6.0, his(&t, "section-ii", "length") / 2.0);
        // Over a whole period the correlation is cos 60°.
        assert!(beside(&t, "section-ii", "rho_whole", harmonic_serial_correlation(1.0, 6.0)));
        let steps = 400_000;
        let r: Vec<f64> = (0..steps).map(|i| harmonic_segment_correlation(i as f64 / steps as f64, h, tau)).collect();
        let share = |p: &dyn Fn(f64) -> bool| 100.0 * r.iter().filter(|&&x| p(x)).count() as f64 / steps as f64;
        let (lo, hi) = r.iter().fold((1.0f64, -1.0f64), |(a, b), &x| (a.min(x), b.max(x)));
        assert!(beside(&t, "section-ii", "lower", lo));
        assert!(beside(&t, "section-ii", "upper", hi));
        // "Roundly": to the nearest per cent.
        assert!(beside(&t, "section-ii", "positive", share(&|x| x > 0.0)));
        assert!(beside(&t, "section-ii", "negative", share(&|x| x < 0.0)));
        let above = share(&|x| x > 0.9);
        // "Nearly 48": below it, by less than a unit.
        assert!(above < 48.0 && above > 47.0);
        assert!(beside(&t, "section-ii", "above_0.9", above));
        assert!(beside(&t, "section-ii", "below_-0.8", share(&|x| x < -0.8)));
        // "About one trial in eight".
        assert!((100.0 / share(&|x| x < -0.8) - his(&t, "section-ii", "one_in")).abs() < 0.5);
    }

    /// §III, p. 14: the serial correlations of a sine of period 360 years.
    #[test]
    fn section_iii_serial_correlations_of_a_sine() {
        let t = figures();
        for k in 1..=10 {
            let ours = harmonic_serial_correlation(k as f64, 360.0);
            let agrees = beside(&t, "section-iii", &format!("r{k}"), ours);
            // r5 is the misprint: cos 5° = 0.99619, printed 0·99169.
            assert_eq!(agrees, k != 5);
            if k == 5 { assert!((ours - 0.99619).abs() < 5e-6) }
        }
    }

    /// Tables II–IV, pp. 17–18: samples of 10 terms from a series with
    /// random differences.
    #[test]
    fn tables_ii_to_iv_random_differences() {
        let t = figures();
        let c = deviation_coefficients(1, 10);
        // Table II's printed coefficients: term t has +j/10 for the j-th
        // difference before it and −(10 − j)/10 for the rest; a's are 0.
        for (s, row) in c.iter().enumerate() {
            assert!(row[0].abs() < 1e-12);
            for j in 1..10 {
                let printed = if j <= s { j as f64 / 10.0 } else { -((10 - j) as f64) / 10.0 };
                assert!((row[j] - printed).abs() < 1e-12);
            }
        }
        for (k, sd) in deviation_sds(&c).iter().enumerate() { assert!(beside(&t, "table-ii", &format!("sd{}", k + 1), *sd)) }
        let r = deviation_correlations(&c);
        for (i, from) in [(1, 2), (2, 3)] {
            for j in from..=10 {
                // r2,5 alone differs: printed −0·01 in row 2, 0·04 in row 5.
                let agrees = beside(&t, "table-iii", &format!("r{i},{j}"), r[i - 1][j - 1]);
                assert_eq!(agrees, (i, j) != (2, 5));
            }
        }
        assert!((r[1][4] + 0.04).abs() < 0.005);
        // Table IV, column 2: the regressions on term 1, and by the
        // symmetry he notes, on term 10 for column 5's terms read backwards.
        let (first, last) = (regressions_on(&c, 0), regressions_on(&c, 9));
        for k in 1..=10 {
            assert!(beside(&t, "table-iv", &format!("expectation:{k}"), 1000.0 * first[k - 1]));
            assert!((first[k - 1] - last[10 - k]).abs() < 1e-12);
        }
        // His experiments' columns, as printed; each starts at his +1000.
        for col in ["ab:1", "cd:10", "together:10"] { assert_eq!(his(&t, "table-iv", col), 1000.0) }
    }

    /// Tables V–VII, pp. 20–22: samples of 10 terms from a series of which
    /// the second differences are random.
    #[test]
    fn tables_v_to_vii_random_second_differences() {
        let t = figures();
        let c = deviation_coefficients(2, 10);
        // Table V's first row as printed.
        let row1 = [-4.5, -4.5, -3.6, -2.8, -2.1, -1.5, -1.0, -0.6, -0.3, -0.1];
        assert!(c[0].iter().zip(row1).all(|(a, b)| (a - b).abs() < 1e-12));
        // His coefficients of s.d. are ours divided by √10: the square root
        // of the mean, not the sum, of the squares (2·635 for term 1, where
        // the sum gives 8.332). The correlations are the same either way.
        for (k, sd) in deviation_sds(&c).iter().enumerate() {
            assert!(beside(&t, "table-v", &format!("sd{}", k + 1), sd / 10f64.sqrt()));
        }
        let r = deviation_correlations(&c);
        // Table VI, every correlation.
        let mut differ = vec![];
        for i in 1..10 {
            for j in i + 1..=10 { if !beside(&t, "table-vi", &format!("r{i},{j}"), r[i - 1][j - 1]) { differ.push((i, j)) } }
        }
        // Three differ: r4,6 by its sign, r4,5 and r7,9 by a unit in the
        // third place.
        assert_eq!(differ, [(4, 5), (4, 6), (7, 9)]);
        assert!((r[3][5] + his(&t, "table-vi", "r4,6")).abs() < 5e-4);
        // The text's figures (p. 20) agree too, but not its claim: "the
        // maximum negative correlation is that between terms 2 and 8 or 3
        // and 9, and is −0·988". His table prints r3,8 = −0·990, and the
        // recomputed lowest is r3,8, −0.98944.
        for (i, j) in [(1, 2), (9, 10), (2, 8), (3, 9)] { assert!(beside(&t, "table-vi", &format!("text:r{i},{j}"), r[i - 1][j - 1])) }
        let min = r.iter().flatten().fold(1.0f64, |a, &b| a.min(b));
        assert!(min == r[2][7] && min < r[1][7] && min < r[2][8] && his(&t, "table-vi", "r3,8") < his(&t, "table-vi", "text:r2,8"));
        let (first, last) = (regressions_on(&c, 0), regressions_on(&c, 9));
        for k in 1..=10 {
            assert!(beside(&t, "table-vii", &format!("first:{k}"), 1000.0 * first[k - 1]));
            assert!(beside(&t, "table-vii", &format!("last:{k}"), 1000.0 * last[k - 1]));
        }
        assert_eq!((his(&t, "table-vii", "ab:1"), his(&t, "table-vii", "cd:10")), (1000.0, 1000.0));
    }

    /// §IV, pp. 30–31: his cards and his scheme of sampling.
    #[test]
    fn section_iv_the_pack() {
        let t = figures();
        // −9 to +9, two zeros: 20 values, mean zero.
        let pack: Vec<f64> = (-9..=9).map(f64::from).chain([0.0]).collect();
        let var = pack.iter().map(|x| x * x).sum::<f64>() / pack.len() as f64;
        assert!(beside(&t, "section-iv", "pack_variance", var));
        assert!(beside(&t, "section-iv", "pack_sd", var.sqrt()));
        assert!(beside(&t, "section-iv", "sd_r", standard_error(0.0, 10.0)));
        // Three series of 100, each in 10 sets of 10; every set of one with
        // every set of another, for the three pairs.
        assert_eq!(his(&t, "section-iv", "sets"), 3.0 * 10.0);
        assert_eq!(his(&t, "section-iv", "correlations"), 3.0 * 10.0 * 10.0);
    }

    /// Table VIII and pp. 32–33: samples of 10 from random series.
    #[test]
    fn table_viii_random_series() {
        let t = figures();
        let (abc, def, total) = (column(&t, "table-viii", "abc"), column(&t, "table-viii", "def"), column(&t, "table-viii", "total"));
        assert_eq!((abc.iter().sum::<f64>(), def.iter().sum::<f64>()), (300.0, 300.0));
        assert!(abc.iter().zip(&def).zip(&total).all(|((a, d), s)| a + d == *s));
        for (col, f) in [("abc", &abc), ("def", &def), ("total", &total)] {
            let (m, s) = grouped_moments(-1.0, 0.1, f);
            beside(&t, "table-viii", &format!("mean:{col}"), m);
            beside(&t, "table-viii", &format!("sd:{col}"), s);
        }
        let sd = standard_error(0.0, 10.0);
        assert!(beside(&t, "table-viii", "se_mean:300", sd / 300f64.sqrt()));
        assert!(beside(&t, "table-viii", "se_mean:600", sd / 600f64.sqrt()));
        assert!(beside(&t, "table-viii", "se_sd:300", sd / 600f64.sqrt()));
        assert!(beside(&t, "table-viii", "se_sd:600", sd / 1200f64.sqrt()));
        // The curve "with the theoretical value of the standard deviation".
        let (y0, m) = limited_range_curve(600.0, 0.1, 1.0 / 10f64.sqrt());
        assert!(beside(&t, "table-viii", "curve_y0", y0));
        assert!(beside(&t, "table-viii", "curve_m", m));
        // χ² of the 600 against it, tails pooled: 16 classes.
        let expected: Vec<f64> = (0..20).map(|i| curve_frequency(y0, m, 0.1, -1.0 + 0.1 * i as f64, -0.9 + 0.1 * i as f64)).collect();
        let (obs, exp) = (pooled_tails(&total), pooled_tails(&expected));
        assert_eq!(obs.len() as f64, his(&t, "table-viii", "n_prime"));
        let (chi, p) = chi_squared(&obs, &exp);
        beside(&t, "table-viii", "chi2", chi);
        beside(&t, "table-viii", "P", p);
        // His P from his χ², by the tables.
        let p_his = chi_squared_tail(his(&t, "table-viii", "n_prime") - 1.0, his(&t, "table-viii", "chi2"));
        assert!(beside(&t, "table-viii", "P", p_his));
        // The two sets as a two-row table: not reproduced (8.39 against his
        // 6·40, the note says how far other poolings go).
        let (chi2, p2) = chi_squared_two_rows(&pooled_tails(&abc), &pooled_tails(&def));
        assert!(!beside(&t, "table-viii", "chi2_two_row", chi2) && (chi2 - 8.385).abs() < 5e-3);
        assert!(!beside(&t, "table-viii", "P_two_row", p2));
        let p_his = chi_squared_tail(15.0, his(&t, "table-viii", "chi2_two_row"));
        assert!((p_his - his(&t, "table-viii", "P_two_row")).abs() < 0.005);
    }

    /// Table X and pp. 33, 36: the serial correlations of A0 to F0.
    #[test]
    fn table_x_serial_correlations_of_the_random_series() {
        let t = figures();
        let series = ["A0", "B0", "C0", "D0", "E0", "F0"];
        let r = |s: &str, k: usize| his(&t, "table-x", &format!("{s}:{k}"));
        let all: Vec<f64> = series.iter().flat_map(|s| (1..=10).map(move |k| (s, k))).map(|(s, k)| r(s, k)).collect();
        // Standard errors 0·1 to 0·105: no |r| falls between them, so the
        // count is the same "whichever value we take".
        assert!(all.iter().all(|x| x.abs() < 0.1 || x.abs() >= 0.105));
        let within = all.iter().filter(|x| x.abs() < 0.1).count() as f64;
        let once = all.iter().filter(|x| x.abs() >= 0.1 && x.abs() < 0.2).count() as f64;
        assert_eq!((within, once, all.len() as f64 - within - once),
            (his(&t, "table-x", "within_se"), his(&t, "table-x", "once_to_twice"), 0.0));
        // The normal expectation, of 60.
        let one = 2.0 * normal_cdf(1.0) - 1.0;
        let two = 2.0 * normal_cdf(2.0) - 1.0;
        assert!(beside(&t, "table-x", "expected:within", 60.0 * one));
        assert!(beside(&t, "table-x", "expected:once_to_twice", 60.0 * (two - one)));
        assert!(beside(&t, "table-x", "expected:beyond", 60.0 * (1.0 - two)));
        assert!(beside(&t, "table-x", "se:100", 1.0 / 100f64.sqrt()));
        assert!(beside(&t, "table-x", "se:90", 1.0 / 90f64.sqrt()));
        // r1 to r9: negatives in A0, B0, C0; positives in D0, E0, F0.
        let count = |ss: &[&str], p: fn(f64) -> bool| ss.iter().flat_map(|s| (1..10).map(move |k| (*s, k))).filter(|(s, k)| p(r(s, *k))).count() as f64;
        assert_eq!(count(&series[..3], |x| x < 0.0), his(&t, "table-x", "negative:abc"));
        assert_eq!(count(&series[3..], |x| x > 0.0), his(&t, "table-x", "positive:def"));
    }

    /// Table IX and pp. 33–36: samples of 10 from series with random
    /// differences.
    #[test]
    fn table_ix_random_differences() {
        let t = figures();
        let (abc, def, total, x1) = (column(&t, "table-ix", "abc"), column(&t, "table-ix", "def"), column(&t, "table-ix", "total"), column(&t, "table-ix", "x1"));
        assert_eq!((abc.iter().sum::<f64>(), def.iter().sum::<f64>(), x1.iter().sum::<f64>()), (300.0, 300.0, 600.0));
        assert!(abc.iter().zip(&def).zip(&total).all(|((a, d), s)| a + d == *s));
        for (fig, f) in [("sd:abc", &abc), ("sd:def", &def), ("sd:combined", &total), ("sd:x1", &x1)] {
            beside(&t, "table-ix", fig, grouped_moments(-1.0, 0.1, f).1);
        }
        beside(&t, "table-ix", "mean:x1", grouped_moments(-1.0, 0.1, &x1).0);
        // The curve "with the same range and standard deviation": his m
        // from his printed σ, and his y0 from his printed m.
        let (_, m) = limited_range_curve(600.0, 0.1, his(&t, "table-ix", "sd:x1"));
        assert!(!beside(&t, "table-ix", "curve_m", m));
        // From X1's s.d. to more places, his m.
        let (_, m_more) = limited_range_curve(600.0, 0.1, grouped_moments(-1.0, 0.1, &x1).1);
        assert!((m_more - his(&t, "table-ix", "curve_m")).abs() < 2e-5);
        let m_his = his(&t, "table-ix", "curve_m");
        let y0 = 600.0 * 0.1 / beta(0.5, m_his + 1.0);
        assert!(beside(&t, "table-ix", "curve_y0", y0));
        // The σ his m implies, 1/√(2m + 3).
        eprintln!("table-ix sd:x1 implied by curve_m: {:.5}", 1.0 / (2.0 * m_his + 3.0).sqrt());
        let expected: Vec<f64> = (0..20).map(|i| curve_frequency(y0, m_his, 0.1, -1.0 + 0.1 * i as f64, -0.9 + 0.1 * i as f64)).collect();
        let (chi, p) = chi_squared(&x1, &expected);
        assert_eq!(x1.len() as f64, his(&t, "table-ix", "n_prime"));
        // 21.72 against his 21·69: near, not to his last digit.
        assert!(!beside(&t, "table-ix", "chi2", chi) && (chi - his(&t, "table-ix", "chi2")).abs() < 0.05);
        beside(&t, "table-ix", "P", p);
        assert!(beside(&t, "table-ix", "P", chi_squared_tail(19.0, his(&t, "table-ix", "chi2"))));
        let (chi2, p2) = chi_squared_two_rows(&abc, &def);
        beside(&t, "table-ix", "chi2_two_row", chi2);
        beside(&t, "table-ix", "P_two_row", p2);
        assert!(beside(&t, "table-ix", "P_two_row", chi_squared_tail(19.0, his(&t, "table-ix", "chi2_two_row"))));
    }

    /// Tables XI and XII and pp. 36–39: samples of 10 from series with
    /// correlated differences, the U-shaped distribution.
    #[test]
    fn tables_xi_and_xii_correlated_differences() {
        let t = figures();
        let (abc, def, total) = (column(&t, "table-xi", "abc"), column(&t, "table-xi", "def"), column(&t, "table-xi", "total"));
        assert_eq!((abc.iter().sum::<f64>(), def.iter().sum::<f64>()), (300.0, 300.0));
        assert!(abc.iter().zip(&def).zip(&total).all(|((a, d), s)| a + d == *s));
        // U-shaped: the end classes are the most frequent, the middle the
        // least.
        assert!(total[0] > total[1] && total[19] > total[18] && total[0..20].iter().all(|f| *f >= total[8].min(total[12])));
        let beyond_9 = total[0] + total[19];
        let beyond_8 = beyond_9 + total[1] + total[18];
        // "A little over one-third".
        assert!(beyond_9 / 600.0 > 1.0 / 3.0 && beyond_9 / 600.0 < 0.4);
        assert!(beside(&t, "table-xi", "beyond_0.8_percent", 100.0 * beyond_8 / 600.0));
        // Table XII spreads Table XI's end classes by hundredths.
        let hundredths: Vec<String> = (90..100).map(|i| format!("{:.2}", i as f64 / 100.0)).collect();
        let sum = |col: &str| hundredths.iter().map(|lo| his(&t, "table-xii", &format!("{col}:{lo}"))).sum::<f64>();
        assert_eq!((sum("positive"), sum("negative"), sum("together")), (total[19], total[0], beyond_9));
        for lo in &hundredths {
            let f = |col: &str| his(&t, "table-xii", &format!("{col}:{lo}"));
            assert_eq!(f("positive") + f("negative"), f("together"));
        }
        assert_eq!(his(&t, "table-xii", "together:0.99"), his(&t, "table-xii", "beyond_0.99"));
        assert!(his(&t, "table-xii", "beyond_0.995") < his(&t, "table-xii", "beyond_0.99"));
    }
}

/// Ours, not the paper's: his experiments of §IV run again by simulation,
/// with his pack (−9 to +9, two zeros) and a seeded stream, many more
/// times than he could. Keyed to his sections and tables.
#[cfg(test)]
mod ours {
    use math::random::SplitMix64;
    use stats::correlation::pearson;

    /// One card from his pack (§IV, p. 30): −9 to +9, two zeros.
    fn card(g: &mut SplitMix64) -> f64 {
        let k = g.below(20) as i64;
        (if k < 10 { k - 9 } else { k - 10 }) as f64
    }

    fn cumulate(v: Vec<f64>) -> Vec<f64> {
        v.into_iter().scan(0.0, |s, x| { *s += x; Some(*s) }).collect()
    }

    /// A random series of n terms (his A0 to F0).
    fn random(g: &mut SplitMix64, n: usize) -> Vec<f64> { (0..n).map(|_| card(g)).collect() }

    /// A series with random differences (his A1 to F1, X1): the first sum.
    fn random_differences(g: &mut SplitMix64, n: usize) -> Vec<f64> { cumulate(random(g, n)) }

    /// A series with correlated differences as he made his A2 to F2 (p. 30):
    /// each difference the sum of 11 successive random terms, so the
    /// differences' serial correlations are 10/11, 9/11, … 1/11, then zero.
    fn correlated_differences(g: &mut SplitMix64, n: usize) -> Vec<f64> {
        let u = random(g, n + 10);
        cumulate((0..n).map(|s| u[s..s + 11].iter().sum()).collect())
    }

    /// A series of which the second differences are random (§III, p. 19):
    /// the second sum.
    fn random_second_differences(g: &mut SplitMix64, n: usize) -> Vec<f64> { cumulate(random_differences(g, n)) }

    /// The correlations between `pairs` independent pairs of samples of n
    /// terms (his Series X1 scheme, p. 34, not the crossed sets of A, B, C).
    fn correlations(seed: u64, pairs: usize, n: usize, make: fn(&mut SplitMix64, usize) -> Vec<f64>) -> Vec<f64> {
        let mut g = SplitMix64(seed);
        (0..pairs).map(|_| { let (x, y) = (make(&mut g, n), make(&mut g, n)); pearson(&x, &y).unwrap_or(0.0) }).collect()
    }

    fn sd(r: &[f64]) -> f64 {
        let m = r.iter().sum::<f64>() / r.len() as f64;
        (r.iter().map(|x| (x - m).powi(2)).sum::<f64>() / r.len() as f64).sqrt()
    }

    fn share(r: &[f64], beyond: f64) -> f64 { r.iter().filter(|x| x.abs() > beyond).count() as f64 / r.len() as f64 }

    const PAIRS: usize = 100_000;

    /// §IV (A), Table VIII: random series, samples of 10. The standard
    /// deviation of r between independent samples of n is 1/√(n − 1) exactly
    /// for normal variables (E r² = 1/(n − 1)), 0.3333 at n = 10; he takes
    /// 1/√10, 0·3162 (p. 31), the large-sample form; his two sets gave
    /// 0·3191 and 0·3263, between the two.
    #[test]
    fn table_viii_random_series_simulated() {
        let r = correlations(1926, PAIRS, 10, random);
        let s = sd(&r);
        eprintln!("random series, n = 10: sd of r {s:.4} (1/√9 = 0.3333, his 1/√10 = 0.3162, his 600: 0·3227)");
        assert!((s - 1.0 / 3.0).abs() < 0.004, "{s}");
    }

    /// §IV (B), Table IX: series with random differences, samples of 10:
    /// against his Series X1 (σ = 0·513, from 600 correlations, so ± about
    /// 0.513/√1200 = 0.015).
    #[test]
    fn table_ix_random_differences_simulated() {
        let r = correlations(1927, PAIRS, 10, random_differences);
        let s = sd(&r);
        eprintln!("random differences, n = 10: sd of r {s:.4} (his X1 0·513)");
        assert!((s - 0.513).abs() < 3.0 * 0.513 / 1200f64.sqrt(), "{s}");
        // Not U-shaped: the middle class is not the rarest.
        let mid = r.iter().filter(|x| x.abs() < 0.1).count();
        let end = r.iter().filter(|x| x.abs() > 0.9).count();
        assert!(mid > end, "{mid} {end}");
    }

    /// §IV (C), Tables XI and XII: series with correlated differences as he
    /// made them, samples of 10, against his 600: 220 beyond ±0·9, 349
    /// beyond ±0·8 (each ± about √(p (1 − p)/600), 0.02). Beyond ±0·8 we
    /// agree (0.583 against 0.582); beyond ±0·9 we find more, 0.42 against
    /// 0.367, 2.8 of his standard errors: his crossed sets (30 independent
    /// sets for 300 correlations) are one candidate, chance another. The
    /// second sum, which §III proposes and Appendix II, C calls equivalent
    /// "in the present respect" (the tilt of a sample), is more extreme
    /// still: its differences are more closely correlated than his.
    #[test]
    fn tables_xi_xii_correlated_differences_simulated() {
        let his: [(f64, f64); 2] = [(0.9, 220.0 / 600.0), (0.8, 349.0 / 600.0)];
        let r = correlations(1928, PAIRS, 10, correlated_differences);
        let second = correlations(1929, PAIRS, 10, random_second_differences);
        for (beyond, p) in his {
            let (ours, ours_second) = (share(&r, beyond), share(&second, beyond));
            let se = (p * (1.0 - p) / 600.0).sqrt();
            eprintln!("n = 10, beyond ±{beyond}: his construction {ours:.4}, second sums {ours_second:.4} (his {p:.4} ± {se:.4})");
            assert!((ours - p).abs() < 3.0 * se, "{beyond}: {ours}");
            assert!(ours_second > ours);
        }
        // U-shaped: the end classes the most frequent.
        let class = |lo: f64| r.iter().filter(|&&x| x >= lo && x < lo + 0.1).count();
        assert!(class(0.9) > class(0.8) && class(0.8) > class(0.0) && class(-1.0) > class(-0.1));
    }

    /// §I with §IV's series: how often two independent series of 46 terms
    /// (his 1866–1911) correlate beyond ±0·9512, his marriages against
    /// mortality. For random series, the ordinary test's "many millions to
    /// one" (p. 4): never in 100,000 pairs. For sums and second sums, often.
    #[test]
    fn section_i_forty_six_years_simulated() {
        let beyond = 0.9512;
        let noise = share(&correlations(1866, PAIRS, 46, random), beyond);
        let walks = share(&correlations(1867, PAIRS, 46, random_differences), beyond);
        let second = share(&correlations(1868, PAIRS, 46, random_second_differences), beyond);
        eprintln!("n = 46, |r| > 0.9512: random {noise:.5}, random differences {walks:.5}, random second differences {second:.5}");
        assert_eq!(noise, 0.0);
        assert!(walks > 0.0 && second > 5.0 * walks, "{walks} {second}");
    }
}

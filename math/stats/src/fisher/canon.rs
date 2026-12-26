//! The papers as printed: each figure the tests use, from
//! data/fisher_1915.tsv and data/fisher_1921.tsv, checked against its
//! quote, then recomputed from his own printed inputs. Where ours differs
//! from his, the test asserts the difference and the table's note says it;
//! his figure stays as printed.

use super::*;
use std::collections::HashMap;

const FISHER_1915: &str = include_str!("../../data/fisher_1915.tsv");
const FISHER_1921: &str = include_str!("../../data/fisher_1921.tsv");
const DOCUMENTS: &str = include_str!("../../data/documents.tsv");

struct Figure { value: f64, printed: String, quote: String, note: String }

struct Paper(HashMap<(String, String), Figure>);

impl Paper {
    fn read(table: &str) -> Paper {
        Paper(table.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "{l}");
            ((f[0].to_string(), f[1].to_string()), Figure {
                value: f[2].parse().unwrap_or_else(|_| panic!("{l}")),
                printed: f[2].to_string(),
                quote: f[5].to_string(),
                note: f[6].to_string(),
            })
        }).collect())
    }

    fn figure(&self, series: &str, figure: &str) -> &Figure {
        self.0.get(&(series.to_string(), figure.to_string())).unwrap_or_else(|| panic!("no {series} {figure}"))
    }

    /// His figure, as printed.
    fn his(&self, series: &str, figure: &str) -> f64 { self.figure(series, figure).value }

    /// Ours beside his: agreeing to his last printed digit (half a unit of
    /// it, plus a little for his inputs' own rounding), or not, and then
    /// the row must carry a note.
    fn beside(&self, series: &str, figure: &str, ours: f64) -> bool {
        let f = self.figure(series, figure);
        let decimals = f.printed.split('.').nth(1).map_or(0, str::len) as i32;
        let agrees = (ours - f.value).abs() <= 1.5 * 0.5 * 10f64.powi(-decimals);
        eprintln!("{series} {figure}: printed {}, recomputed {ours:.7}{}", f.printed,
            if agrees { String::new() } else { format!("  DIFFERS by {:+.2e}: {}", ours - f.value, f.note) });
        assert!(agrees || !f.note.is_empty(), "{series} {figure}: no note for a difference");
        agrees
    }

    /// Ours beside his where the paper and ours are known to differ: the
    /// difference is asserted, and its note required.
    fn differs(&self, series: &str, figure: &str, ours: f64) {
        assert!(!self.beside(series, figure, ours), "{series} {figure}: expected to differ");
    }
}

/// A quote with its numbers as plain digits: digit-grouping commas and
/// points after a number's decimal point dropped (".010,000,3" and
/// "0.026.267" as printed).
fn plain(quote: &str) -> String {
    let c: Vec<char> = quote.chars().collect();
    let mut out = String::new();
    let mut decimal = false;
    for i in 0..c.len() {
        let between = i > 0 && i + 1 < c.len() && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit();
        if matches!(c[i], '.' | '·') {
            if decimal && between { continue }
            decimal = true;
        } else if c[i] == ',' && decimal && between {
            continue;
        } else if !c[i].is_ascii_digit() {
            decimal = false;
        }
        out.push(c[i]);
    }
    out
}

fn every_figure_is_in_its_quote(paper: &Paper, document: &str) {
    assert!(DOCUMENTS.lines().any(|l| l.starts_with(&format!("{document}\t"))));
    for ((series, figure), f) in &paper.0 {
        let quote = plain(&f.quote);
        let magnitude = f.printed.trim_start_matches('-');
        let bare = magnitude.strip_prefix('0').filter(|s| s.starts_with('.')).unwrap_or(magnitude);
        let found = [magnitude, bare].iter().any(|m| quote.contains(m) || quote.contains(&m.replace('.', "·")));
        assert!(found, "{series} {figure}: {} not in {}", f.printed, f.quote);
        if f.printed.starts_with('-') {
            assert!(f.quote.contains(['-', '—', '−']), "{series} {figure}: no minus in {}", f.quote);
        }
    }
}

fn p1915() -> Paper { Paper::read(FISHER_1915) }
fn p1921() -> Paper { Paper::read(FISHER_1921) }

#[test]
fn every_1915_figure_is_in_its_quote() {
    let p = p1915();
    assert_eq!(p.0.len(), 347);
    every_figure_is_in_its_quote(&p, "fisher-1915");
}

#[test]
fn every_1921_figure_is_in_its_quote() {
    let p = p1921();
    assert_eq!(p.0.len(), 259);
    every_figure_is_in_its_quote(&p, "fisher-1921");
}

/// Table I, p. 26: z = tanh⁻¹ r for r = .00 to .99, seven decimals.
#[test]
fn table_i_recomputed() {
    let p = p1921();
    for k in 0..100 {
        let r = k as f64 / 100.0;
        assert!(p.beside("table-i", &format!("z r={r:.2}"), z(r)));
    }
}

/// Ex. I, p. 11: an intraclass ("fraternal") correlation 0.6000 from 13
/// pairs; the correction +1/(2(n − 1)) and the probable error of z,
/// 0.67449/√(n − 3/2), of section 2.
#[test]
fn ex_i_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-i", f);
    let n = h("n");
    // tanh⁻¹ 0.6 is 0.693147 (his own Table I prints .693,147,2): 0.6930
    // is one unit low in the fourth place.
    p.differs("ex-i", "z", z(h("r")));
    assert!(p.beside("ex-i", "correction", intraclass_correction(n)));
    assert!(p.beside("ex-i", "population-z", h("z") + h("correction")));
    assert!(p.beside("ex-i", "population-r", r(h("population-z"))));
    assert!(p.beside("ex-i", "probable-error", PROBABLE_ERROR * intraclass_standard_error(n)));
    assert!(p.beside("ex-i", "lower-z", h("population-z") - h("probable-error")));
    assert!(p.beside("ex-i", "higher-z", h("population-z") + h("probable-error")));
    assert!(p.beside("ex-i", "lower-r", r(h("lower-z"))));
    assert!(p.beside("ex-i", "higher-r", r(h("higher-z"))));
    assert!(p.beside("ex-i", "distance-lower", h("population-r") - h("lower-r")));
    assert!(p.beside("ex-i", "distance-higher", h("higher-r") - h("population-r")));
    assert!(p.beside("ex-i", "distance-mean", (h("distance-lower") + h("distance-higher")) / 2.0));
    assert_eq!(h("formula-constant"), PROBABLE_ERROR);
    // The probable error of r by the formula he quotes, 0.67449 (1 −
    // r²)/√(n − 1): with r = 0.6000, 0.1246; with the population value
    // 0.6259, 0.1184. Neither is his 0.1238.
    let with_r = PROBABLE_ERROR * (1.0 - h("r").powi(2)) / (n - 1.0).sqrt();
    let with_population = PROBABLE_ERROR * (1.0 - h("population-r").powi(2)) / (n - 1.0).sqrt();
    eprintln!("ex-i formula with r = {:.4}: {with_r:.5}; with {:.4}: {with_population:.5}", h("r"), h("population-r"));
    p.differs("ex-i", "formula", with_r);
    p.differs("ex-i", "formula", with_population);
}

/// Ex. II, p. 11: the chance of the sample of Ex. I from ρ = 0.30 and 0.95.
#[test]
fn ex_ii_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-ii", f);
    assert!(p.beside("ex-ii", "hypothesis-1-z", z(h("hypothesis-1-r"))));
    assert!(p.beside("ex-ii", "hypothesis-2-z", z(h("hypothesis-2-r"))));
    assert_eq!((h("sample-r"), h("sample-z")), (p.his("ex-i", "population-r"), p.his("ex-i", "population-z")));
    assert!(p.beside("ex-ii", "difference-1", h("sample-z") - h("hypothesis-1-z")));
    assert!(p.beside("ex-ii", "difference-2", h("hypothesis-2-z") - h("sample-z")));
    // His standard error 0.2887 is 1/√(n − 1) = 1/√12, not the 1/√(n − 3/2)
    // of his section 2, whose 0.67449 multiple is Ex. I's probable error.
    let n = p.his("ex-i", "n");
    p.differs("ex-ii", "standard-error", intraclass_standard_error(n));
    assert!((1.0 / (n - 1.0).sqrt() - h("standard-error")).abs() < 5e-5);
    assert!(p.beside("ex-ii", "ratio-1", h("difference-1") / h("standard-error")));
    assert!(p.beside("ex-ii", "ratio-2", h("difference-2") / h("standard-error")));
    assert!(p.beside("ex-ii", "p-1", two_sided(h("ratio-1"))));
    assert!(p.beside("ex-ii", "p-2", two_sided(h("ratio-2"))));
}

/// Ex. III, p. 15: an interclass correlation 0.6000 from 25 pairs, the
/// correction −r/(2(n − 1)) and the probable error 0.67449/√(n − 3) of
/// section 3.
#[test]
fn ex_iii_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-iii", f);
    let n = h("n");
    p.differs("ex-iii", "z", z(h("r")));
    assert!(p.beside("ex-iii", "correction", correction(h("r"), n)));
    assert!(p.beside("ex-iii", "population-z", h("z") + h("correction")));
    assert!(p.beside("ex-iii", "population-r", r(h("population-z"))));
    assert!(p.beside("ex-iii", "probable-error", PROBABLE_ERROR * standard_error(n)));
    assert!(p.beside("ex-iii", "lower-z", h("population-z") - h("probable-error")));
    assert!(p.beside("ex-iii", "higher-z", h("population-z") + h("probable-error")));
    assert!(p.beside("ex-iii", "lower-r", r(h("lower-z"))));
    assert!(p.beside("ex-iii", "higher-r", r(h("higher-z"))));
    // The Cooperative Study's optimum, by the formula he quotes from it
    // (p. 13), and his own 1915 first approximation (p. 521).
    assert!(p.beside("ex-iii", "cooperative-study", cooperative_optimum(h("r"), n)));
    eprintln!("ex-iii 1915 optimum r/(1 + (1 − r²)/2n): {:.5}", optimum(h("r"), n));
    // 0.46225 rests on the Study's a priori distribution of ρ, which this
    // paper quotes but does not give: as printed only.
    assert_eq!(h("cooperative-study-final"), 0.46225);
}

/// Ex. IV, p. 17: the weighted mean of two interclass correlations, weights
/// n − 3 on the scale of z.
#[test]
fn ex_iv_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-iv", f);
    assert_eq!(h("first-z"), p.his("ex-iii", "z"));
    assert_eq!(h("first-correction"), p.his("ex-iii", "correction"));
    assert!(p.beside("ex-iv", "first-corrected", h("first-z") + h("first-correction")));
    assert!(p.beside("ex-iv", "second-z", z(h("second-r"))));
    assert!(p.beside("ex-iv", "second-correction", correction(h("second-r"), h("second-n"))));
    assert!(p.beside("ex-iv", "second-corrected", h("second-z") + h("second-correction")));
    assert!(p.beside("ex-iv", "first-weight", p.his("ex-iii", "n") - 3.0));
    assert!(p.beside("ex-iv", "second-weight", h("second-n") - 3.0));
    assert!(p.beside("ex-iv", "first-product", h("first-corrected") * h("first-weight")));
    assert!(p.beside("ex-iv", "second-product", h("second-corrected") * h("second-weight")));
    assert!(p.beside("ex-iv", "weight", h("first-weight") + h("second-weight")));
    assert!(p.beside("ex-iv", "product", h("first-product") + h("second-product")));
    assert!(p.beside("ex-iv", "mean-z", h("product") / h("weight")));
    assert!(p.beside("ex-iv", "mean-r", r(h("mean-z"))));
}

/// Ex. V, p. 21: Harris's correlations within trees of 100 pods, s = 100,
/// by (VII).
#[test]
fn ex_v_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-v", f);
    let s = h("s");
    assert!(p.beside("ex-v", "tanh-phi", (s - 2.0) / s));
    assert!(p.beside("ex-v", "phi", phi(s)));
    for place in ["meramec", "lawrence"] {
        let f = |x: &str| format!("{place}-{x}");
        let n = h(&f("n"));
        assert!(p.beside("ex-v", &f("1-r"), 1.0 - h(&f("r"))));
        assert!(p.beside("ex-v", &f("tanh"), 1.0 - 2.0 * (s - 1.0) / s * h(&f("1-r"))));
        assert!(p.beside("ex-v", &f("z-phi"), z(h(&f("tanh")))));
        assert!(p.beside("ex-v", &f("z"), h("phi") + h(&f("z-phi"))));
        assert!(p.beside("ex-v", &f("weight"), intraclass_weight(s, n)));
        let pe = PROBABLE_ERROR / h(&f("weight")).sqrt();
        if !p.beside("ex-v", &f("probable-error"), pe) { assert!((pe - h(&f("probable-error"))).abs() < 1.5e-5) }
        assert!(p.beside("ex-v", &f("ratio"), h(&f("z")) / h(&f("probable-error"))));
    }
    assert!(p.beside("ex-v", "harris-ratio-meramec", h("meramec-r") / h("meramec-harris")));
    assert!(p.beside("ex-v", "harris-ratio-lawrence", h("lawrence-r") / h("lawrence-harris")));
}

/// Ex. VI, p. 22: the difference of two of Harris's correlations, by his
/// probable errors and by (VII) with the correction +1/(2n).
#[test]
fn ex_vi_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-vi", f);
    let s = p.his("ex-v", "s");
    assert!(p.beside("ex-vi", "harris-difference", h("lawrence-r") - h("meramec-r")));
    let harris = (h("meramec-harris").powi(2) + h("lawrence-harris").powi(2)).sqrt();
    p.differs("ex-vi", "harris-difference-probable-error", harris);
    for place in ["meramec", "lawrence"] {
        let f = |x: &str| format!("{place}-{x}");
        let n = p.his("ex-v", &f("n"));
        assert!(p.beside("ex-vi", &f("1-r"), 1.0 - h(&f("r"))));
        assert!(p.beside("ex-vi", &f("tanh"), 1.0 - 2.0 * (s - 1.0) / s * h(&f("1-r"))));
        assert!(p.beside("ex-vi", &f("z-phi"), z(h(&f("tanh")))));
        assert!(p.beside("ex-vi", &f("correction"), 1.0 / (2.0 * n)));
        assert!(p.beside("ex-vi", &f("optimum"), h(&f("z-phi")) + h(&f("correction"))));
    }
    assert!(p.beside("ex-vi", "difference", h("lawrence-optimum") - h("meramec-optimum")));
    let pe = (p.his("ex-v", "meramec-probable-error").powi(2) + p.his("ex-v", "lawrence-probable-error").powi(2)).sqrt();
    assert!(p.beside("ex-vi", "difference-probable-error", pe));
}

/// Ex. VII, p. 22: Pearson's ash leaves (Homotyposis, 1900), s = 26.
#[test]
fn ex_vii_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-vii", f);
    let s = h("s");
    // His "φ = .9231" is tanh φ = (s − 2)/s; φ itself is 1.6094 (Table II,
    // p. 28, prints 1.609,437,9 for s = 26).
    assert!(((s - 2.0) / s - h("phi")).abs() < 5e-5);
    p.differs("ex-vii", "phi", phi(s));
    for place in ["buckinghamshire", "dorsetshire", "monmouthshire"] {
        let f = |x: &str| format!("{place}-{x}");
        let n = h(&f("n"));
        assert!(p.beside("ex-vii", &f("z-phi"), intraclass_z_minus_phi(h(&f("r")), s)));
        let pe = PROBABLE_ERROR / intraclass_weight(s, n).sqrt();
        if !p.beside("ex-vii", &f("probable-error"), pe) { assert!((pe - h(&f("probable-error"))).abs() < 2.5e-4) }
        assert!(p.beside("ex-vii", &f("lower-z"), h(&f("z-phi")) - h(&f("probable-error"))));
        assert!(p.beside("ex-vii", &f("upper-z"), h(&f("z-phi")) + h(&f("probable-error"))));
        assert!(p.beside("ex-vii", &f("lower-r"), intraclass_r(h(&f("lower-z")), s)));
        assert!(p.beside("ex-vii", &f("upper-r"), intraclass_r(h(&f("upper-z")), s)));
        assert!(p.beside("ex-vii", &f("quartile-distance"), (h(&f("upper-r")) - h(&f("lower-r"))) / 2.0));
        let eight = PROBABLE_ERROR / (8.0 * n).sqrt();
        if !p.beside("ex-vii", &f("8n"), eight) { assert!((eight - h(&f("8n"))).abs() < 1.5e-4) }
        // Pearson's own probable errors, "less than half their true values".
        assert!(h(&f("given")) < h(&f("probable-error")) / 2.0);
    }
}

/// Ex. VIII, p. 23: twins, 39 pairs measured in 6 traits.
#[test]
fn ex_viii_recomputed() {
    let p = p1921();
    let h = |f: &str| p.his("ex-viii", f);
    let (s, n) = (h("s"), h("n"));
    assert!(p.beside("ex-viii", "phi", phi(s)));
    assert!(p.beside("ex-viii", "weight", intraclass_weight(s, n)));
    assert!(p.beside("ex-viii", "probable-error", PROBABLE_ERROR / h("weight").sqrt()));
    assert!(p.beside("ex-viii", "z", h("phi") + intraclass_z_minus_phi(h("r"), s)));
    assert!(p.beside("ex-viii", "hypothesis-z", h("phi") + intraclass_z_minus_phi(h("hypothesis-r"), s)));
    // 195 independent pairs: 39 pairs in 6 traits, 6·5/2 = 15 pairs of
    // traits... he says 195; 39·5 = 195.
    assert_eq!(h("original-pairs"), n * (s - 1.0));
    assert!(p.beside("ex-viii", "original-ratio", (h("hypothesis-r") - h("r")) / h("original-probable-error")));
    assert!(p.beside("ex-viii", "ratio", (h("hypothesis-z") - h("z")) / h("probable-error")));
    // P for a deviation of so many probable errors, both tails.
    p.differs("ex-viii", "original-p", two_sided(h("original-ratio") * PROBABLE_ERROR));
    p.differs("ex-viii", "p", two_sided(h("ratio") * PROBABLE_ERROR));
}

/// P. 25: the likelihood, its maximum 1, at one to four probable errors
/// and one to three standard errors from the optimum: e^(−x²/2).
#[test]
fn likelihood_recomputed() {
    let p = p1921();
    for k in 1..=4 {
        let x = k as f64 * PROBABLE_ERROR;
        p.beside("likelihood", &format!("probable-error-{k}"), (-x * x / 2.0).exp());
    }
    for k in 1..=3 {
        let x = k as f64;
        p.beside("likelihood", &format!("standard-error-{k}"), (-x * x / 2.0).exp());
    }
    p.differs("likelihood", "standard-error-1", (-0.5f64).exp());
}

/// Section 2, p. 12: β2 of z for 13 pairs within classes of 2.
#[test]
fn section_2_recomputed() {
    assert!(p1921().beside("section-2", "beta2-n13", intraclass_beta2(13.0)));
}

/// P. 512: samples of 4, ρ = ·6608 (p. 517, "the particular case"):
/// Fisher's calculated frequencies against "Student's" 745 observations,
/// and Soper's approximation.
#[test]
fn student_recomputed() {
    let p = p1915();
    let h = |f: &str| p.his("student", f);
    let rho = p.his("mean-n4", "rho-6608");
    let lows = [0.905, 0.805, 0.705, 0.605, 0.505, 0.405, 0.305, 0.205, 0.105, 0.005,
        -0.095, -0.195, -0.295, -0.395, -0.495, -0.595, -0.695, -0.795, -0.895, -1.0];
    let key = |x: f64| if x == -1.0 { "-1".to_string() } else { format!("{x:.3}") };
    let total = h("observed-total");
    let mut sums = [0.0; 3];
    for (i, &lo) in lows.iter().enumerate() {
        let hi = if i == 0 { 1.0 } else { lows[i - 1] };
        let m = total * probability(lo, hi, rho, 4.0);
        p.beside("student", &format!("m {}", key(lo)), m);
        for (j, f) in ["m", "observed", "soper"].iter().enumerate() { sums[j] += h(&format!("{f} {}", key(lo))) }
    }
    assert!(sums.iter().all(|s| (s - total).abs() < 1e-9), "{sums:?}");
    let (mut chi2, mut chi2_soper) = (0.0, 0.0);
    for pair in lows.chunks(2) {
        let lo = pair[1];
        let get = |f: &str| pair.iter().map(|&x| h(&format!("{f} {}", key(x)))).sum::<f64>();
        let (m, o, s) = (get("m"), get("observed"), get("soper"));
        assert!(p.beside("student", &format!("e {}", key(lo)), o - m));
        assert!(p.beside("student", &format!("e-soper {}", key(lo)), o - s));
        assert!(p.beside("student", &format!("e2m {}", key(lo)), h(&format!("e {}", key(lo))).powi(2) / m));
        assert!(p.beside("student", &format!("e2m-soper {}", key(lo)), h(&format!("e-soper {}", key(lo))).powi(2) / s));
        chi2 += h(&format!("e2m {}", key(lo)));
        chi2_soper += h(&format!("e2m-soper {}", key(lo)));
    }
    assert!(p.beside("student", "chi2", chi2));
    assert!(p.beside("student", "chi2-soper", chi2_soper));
}

/// P. 517: the mean of r for n = 4, Soper's I and II and Fisher's III.
#[test]
fn mean_four_recomputed() {
    let p = p1915();
    for k in [1, 2, 3, 4, 5, 6, 7, 8, 9] {
        let rho = k as f64 / 10.0;
        let at = |f: &str| format!("{f} rho={rho:.4}");
        p.beside("mean-n4", &at("I"), soper_i(rho, 4.0));
        p.beside("mean-n4", &at("II"), soper_ii(rho, 4.0));
        p.beside("mean-n4", &at("III"), mean_four(rho));
    }
    let rho = 0.95;
    p.beside("mean-n4", "I rho=0.9500", soper_i(rho, 4.0));
    p.beside("mean-n4", "II rho=0.9500", soper_ii(rho, 4.0));
    p.beside("mean-n4", "III rho=0.9500", mean_four(rho));
    let rho = p.his("mean-n4", "rho-6608");
    assert!(p.beside("mean-n4", "rbar-6608", mean_four(rho)));
    eprintln!("mean-n4 at ρ = {rho}: Soper I {:.4}, II {:.4}", soper_i(rho, 4.0), soper_ii(rho, 4.0));
}

/// P. 519: σ², β1 and β2 of t, from his formulae on p. 518–519. β2 from
/// the formula with its last term's 6 removed (`ours::fourth_as_tabled`):
/// as printed, 6(n − 2)(3n² − 11n + 12)τ⁴/((n − 3)⁴(n − 5)), the formula
/// misses his own table wherever τ² > 0, while without the 6 it gives the
/// table and the exact density both (ours::t_moments_against_the_exact_density).
#[test]
fn t_moments_recomputed() {
    let p = p1915();
    let mut seen = 0;
    let columns = ["0.00", ".01", ".03", ".10", ".30", "1.00", "3.00", "10.00", "30.00", "100.00", "inf"];
    for n in [8.0, 13.0, 18.0, 23.0, 33.0, 43.0, 53.0] {
        for c in columns {
            let tau = if c == "inf" { 1e7 } else { c.parse::<f64>().unwrap().sqrt() };
            let s2 = t_variance(tau, n);
            let beta2 = super::ours::fourth_as_tabled(tau, n) / (s2 * s2);
            let printed = t_fourth(tau, n) / (s2 * s2);
            let figure = format!("beta2 n={n} tau2={c}");
            if c == "inf" || (c != "0.00" && c.parse::<f64>().unwrap() >= 1.0) { assert!((printed - p.his("t-moments", &figure)).abs() > 1e-3, "{figure}") }
            for (table, ours) in [("sigma2", s2), ("beta1", t_third(tau, n).powi(2) / s2.powi(3)), ("beta2", beta2)] {
                let figure = format!("{table} n={n} tau2={}", if c == "0.00" { ".00" } else { c });
                if p.0.contains_key(&("t-moments".to_string(), figure.clone())) {
                    p.beside("t-moments", &figure, ours);
                    seen += 1;
                }
            }
        }
    }
    assert_eq!(seen, 7 * (9 + 10 + 11));
}

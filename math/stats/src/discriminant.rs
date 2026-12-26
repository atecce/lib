//! The linear discriminant, after R. A. Fisher, "The Use of Multiple
//! Measurements in Taxonomic Problems", Annals of Eugenics 7 (1936),
//! 179–188: of all linear compounds X = λ1 x1 + … + λp xp of several
//! measurements, the one whose difference between two populations is
//! greatest relative to its variation within them.
//!
//! His terms come first, in his notation and in his order (§II–§VI): d_p
//! the differences of the specific means, S_pq the sums of squares and
//! products of deviations from the specific means, s_pq the "matrix of
//! multipliers reciprocal" to S (Table IV), λ the coefficients solving
//! equations (1), D = Σλd the difference of the compound's means and
//! S = ΣΣ λp λq S_pq its sum of squares within species; then his analysis
//! of variance of the compound (Tables V–VII), his test of significance
//! (z, §V), and the compound for three species that tests whether
//! I. versicolor lies two-thirds of the way from I. setosa to I. virginica
//! (§VI). His example is Edgar Anderson's irises, Table I
//! (data/fisher_1936.tsv); the tests reproduce his printed figures
//! (data/fisher_1936_figures.tsv), then recompute them from the table.
//!
//! The modern form, S_W⁻¹(μ1 − μ2), and classification by it, follow,
//! marked as ours. A sample is its rows: one plant each, its p measurements
//! in a fixed order.

/// The specific means of one sample, measurement by measurement (Table II).
pub fn means(sample: &[Vec<f64>]) -> Vec<f64> {
    let p = sample.first().map_or(0, Vec::len);
    let n = sample.len() as f64;
    (0..p).map(|j| sample.iter().map(|r| r[j]).sum::<f64>() / n).collect()
}

/// d_p, the differences of two samples' means, a's less b's (Table II's
/// "Difference (V − S)").
pub fn differences(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

/// S_pq of one sample: the sums of squares and products of deviations from
/// its own means (Table VIII, a block for each species).
pub fn sums_of_squares_and_products(sample: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let m = means(sample);
    let p = m.len();
    (0..p).map(|i| (0..p).map(|j| {
        sample.iter().map(|r| (r[i] - m[i]) * (r[j] - m[j])).sum()
    }).collect()).collect()
}

/// Σ w_k S_k: matrices of sums of squares and products added with weights.
/// Within species, two samples' S's add with weight 1 (Table III is
/// setosa's and versicolor's, "98 degrees of freedom", p. 179). For a
/// compound of means with coefficients c_k the weights are c_k²: §VI's
/// 4vi + ve − 5se takes the three species' S's by 16, 1 and 25 (p. 186).
pub fn weighted_sums(terms: &[(f64, &[Vec<f64>])]) -> Vec<Vec<f64>> {
    let p = terms.first().map_or(0, |t| t.1.len());
    (0..p).map(|i| (0..p).map(|j| terms.iter().map(|(w, s)| w * s[i][j]).sum()).collect()).collect()
}

/// Σ c_k m_k: means compounded with coefficients (§VI's 4vi + ve − 5se,
/// Table VIII's first column for that block).
pub fn weighted_means(terms: &[(f64, &[f64])]) -> Vec<f64> {
    let p = terms.first().map_or(0, |t| t.1.len());
    (0..p).map(|j| terms.iter().map(|(c, m)| c * m[j]).sum()).collect()
}

/// s_pq, "the matrix of multipliers reciprocal to the matrix of S" (Table
/// IV): equations (1) solved with unity for one difference and zero for
/// the others, in turn. None when S is singular.
pub fn reciprocal(s: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    math::matrix::inverse(s)
}

/// λ, the solution of equations (1), p. 181,
///
///   S11 λ1 + S12 λ2 + S13 λ3 + S14 λ4 = d1,  …,  S14 λ1 + … + S44 λ4 = d4,
///
/// found as he finds it: "multiplying the columns of the matrix in Table IV
/// by the observed differences" (p. 182), λ_p = Σ_q s_pq d_q. The
/// coefficients maximizing D²/S are proportional to these.
pub fn coefficients(s: &[Vec<f64>], d: &[f64]) -> Option<Vec<f64>> {
    Some(multiply(&reciprocal(s)?, d))
}

/// The linear compound X = Σ λ_p x_p of one plant's measurements.
pub fn compound(lambda: &[f64], x: &[f64]) -> f64 {
    lambda.iter().zip(x).map(|(l, v)| l * v).sum()
}

/// S = Σ_p Σ_q λ_p λ_q S_pq, the compound's sum of squares within species
/// (p. 179), computed as he lays it out on p. 182: each row Σ_q S_pq λ_q
/// first, then those rows compounded with λ.
pub fn sum_of_squares(lambda: &[f64], s: &[Vec<f64>]) -> f64 {
    compound(lambda, &multiply(s, lambda))
}

/// Rescaled so that the first coefficient is unity: "if we choose to take
/// the coefficient of sepal length to be unity" (p. 182), each λ_p / λ1.
pub fn unit_first(lambda: &[f64]) -> Vec<f64> {
    lambda.iter().map(|l| l / lambda[0]).collect()
}

/// An analysis of variance of a compound between and within species, as in
/// Tables V, VI and VII: degrees of freedom and sums of squares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Analysis {
    pub between_df: usize,
    pub between: f64,
    pub within_df: usize,
    pub within: f64,
}

impl Analysis {
    pub fn total_df(&self) -> usize { self.between_df + self.within_df }
    pub fn total(&self) -> f64 { self.between + self.within }
}

/// Tables V and VI: a compound of p measurements whose specific means
/// differ by `difference` and whose sum of squares within species is
/// `within`, for samples of n1 and n2. The sum of squares between species
/// "must be 25D²" (p. 183), n1n2/(n1 + n2) D² in general; it takes p
/// degrees of freedom and the within n1 + n2 − 1 − p, since "in addition to
/// the specific means, we have used three adjustable ratios" (p. 183).
pub fn analysis_of_variance(n1: usize, n2: usize, p: usize, difference: f64, within: f64) -> Analysis {
    let k = (n1 * n2) as f64 / (n1 + n2) as f64;
    Analysis { between_df: p, between: k * difference * difference, within_df: n1 + n2 - 1 - p, within }
}

/// Table VII (§IV, the analogy of partial regression): y given the values
/// n2/(n1 + n2) and −n1/(n1 + n2) in the two species and regressed on the
/// measurements. With D = Σλd from the crude coefficients (Table VI, where
/// D = S), the total is n1n2/(n1 + n2), the regression
/// (n1n2/(n1 + n2))² D / (1 + n1n2/(n1 + n2) D) ("25²D/1 + 25D") and the
/// remainder n1n2/(n1 + n2) / (1 + n1n2/(n1 + n2) D) ("25/1 + 25D").
pub fn regression_analogy(n1: usize, n2: usize, p: usize, d: f64) -> Analysis {
    let k = (n1 * n2) as f64 / (n1 + n2) as f64;
    Analysis { between_df: p, between: k * k * d / (1.0 + k * d), within_df: n1 + n2 - 1 - p, within: k / (1.0 + k * d) }
}

/// R² = 25D/(1 + 25D), p. 185: the multiple correlation of y with the
/// measurements, n1n2/(n1 + n2) for 25 in general, D from the crude λ.
pub fn multiple_correlation_squared(n1: usize, n2: usize, d: f64) -> f64 {
    let k = (n1 * n2) as f64 / (n1 + n2) as f64;
    k * d / (1.0 + k * d)
}

/// §V, the test of significance: z = ½ log of the ratio of the mean
/// squares, between over within, natural logarithms ("½ (log 95 − log 4 +
/// log 25 + log D)", p. 185); to be judged by his table of z for the two
/// degrees of freedom.
pub fn z(a: &Analysis) -> f64 {
    0.5 * ((a.between / a.between_df as f64) / (a.within / a.within_df as f64)).ln()
}

/// "By logarithmic interpolation" (p. 183): the frequency at `x`, the
/// logarithm of the frequency taken as linear in x between (x0, f0) and
/// (x1, f1), two entries of a table.
pub fn log_interpolate((x0, f0): (f64, f64), (x1, f1): (f64, f64), x: f64) -> f64 {
    (f0.ln() + (x - x0) / (x1 - x0) * (f1.ln() - f0.ln())).exp()
}

fn multiply(m: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    m.iter().map(|row| compound(row, v)).collect()
}

// Ours, not the paper's: the same discriminant in matrix form, and
// classification by it.

/// Ours: the pooled within-groups covariance S_W = Σ_k S_k / (N − g), N
/// plants in g groups. Fisher's Table III is (N − g) S_W for setosa and
/// versicolor: 98 S_W.
pub fn pooled_covariance(samples: &[&[Vec<f64>]]) -> Vec<Vec<f64>> {
    let n: usize = samples.iter().map(|s| s.len()).sum();
    let s: Vec<Vec<Vec<f64>>> = samples.iter().map(|s| sums_of_squares_and_products(s)).collect();
    let terms: Vec<(f64, &[Vec<f64>])> = s.iter().map(|m| (1.0 / (n - samples.len()) as f64, m.as_slice())).collect();
    weighted_sums(&terms)
}

/// Ours: the discriminant direction w = S_W⁻¹(μ1 − μ2), equations (1) in
/// matrix form, S λ = d. With S_W = S/(N − 2), w = (N − 2) λ: the same
/// direction, his λ scaled by the degrees of freedom.
pub fn direction(s_w: &[Vec<f64>], mu1: &[f64], mu2: &[f64]) -> Option<Vec<f64>> {
    coefficients(s_w, &differences(mu1, mu2))
}

/// Ours: the group nearest `x` by Mahalanobis distance in the pooled
/// covariance, (x − μ_k)' S_W⁻¹ (x − μ_k) least: linear discriminant
/// analysis with equal priors, for any number of groups (for two it is
/// the side of the midpoint of the means on Fisher's compound). `s_w_inv`
/// is S_W⁻¹, `means` the groups' means; the index of the nearest.
pub fn nearest(s_w_inv: &[Vec<f64>], means: &[Vec<f64>], x: &[f64]) -> usize {
    let distance = |m: &Vec<f64>| { let e = differences(x, m); compound(&e, &multiply(s_w_inv, &e)) };
    (0..means.len()).min_by(|&a, &b| distance(&means[a]).total_cmp(&distance(&means[b]))).unwrap_or(0)
}

/// Ours: the upper tail of the standard normal distribution, P(Z > x),
/// by Laplace's continued fraction, φ(x) / (x + 1/(x + 2/(x + 3/(x + …)))),
/// for x ≥ 2 (summed from 200 terms down: to double precision there), and
/// by the series of erf below it. What Fisher read from his table
/// (Statistical Methods, Table II) on p. 183.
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

/// The paper as printed: Table I (data/fisher_1936.tsv) and every other
/// figure the tests use (data/fisher_1936_figures.tsv), checked against its
/// quote, then recomputed: first from his own printed intermediate figures,
/// then from Table I. Where ours differs from his, the test asserts the
/// difference and the figure's note says it; his figure stays as printed.
#[cfg(test)]
mod canon {
    use super::*;
    use std::collections::HashMap;

    const TABLE: &str = include_str!("../data/fisher_1936.tsv");
    const FIGURES: &str = include_str!("../data/fisher_1936_figures.tsv");
    const CIRCULATING: &str = include_str!("../data/fisher_1936_circulating.tsv");
    const DOCUMENTS: &str = include_str!("../data/documents.tsv");

    const SPECIES: [&str; 3] = ["setosa", "versicolor", "virginica"];
    const COLUMNS: [&str; 4] = ["sepal_length", "sepal_width", "petal_length", "petal_width"];

    fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
        text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect())
    }

    /// Table I, by species: each a sample of 50 rows of 4.
    fn table() -> HashMap<&'static str, Vec<Vec<f64>>> {
        let mut t: HashMap<&str, Vec<Vec<f64>>> = HashMap::new();
        for f in rows(TABLE) {
            assert_eq!(f.len(), 8, "{f:?}");
            let species = SPECIES.into_iter().find(|s| *s == f[0]).expect("a species");
            let sample = t.entry(species).or_default();
            assert_eq!(f[1].parse::<usize>().unwrap(), sample.len() + 1, "{f:?}: plants in order");
            assert_eq!((f[6], f[7]), ("fisher-1936", "180"));
            sample.push(f[2..6].iter().map(|v| v.parse().unwrap()).collect());
        }
        t
    }

    struct Figure { value: f64, printed: String, quote: String, note: String }

    fn figures() -> HashMap<(String, String), Figure> {
        rows(FIGURES).map(|f| {
            assert_eq!(f.len(), 7, "{f:?}");
            assert_eq!(f[3], "fisher-1936");
            ((f[0].to_string(), f[1].to_string()), Figure {
                value: f[2].parse().unwrap(),
                printed: f[2].to_string(),
                quote: f[5].to_string(),
                note: f[6].to_string(),
            })
        }).collect()
    }

    type Figures = HashMap<(String, String), Figure>;

    /// His figure, as printed.
    fn his(t: &Figures, series: &str, figure: &str) -> f64 {
        t.get(&(series.to_string(), figure.to_string())).unwrap_or_else(|| panic!("{series} {figure}")).value
    }

    /// His printed matrix: S_pq (or s_pq, `letter` "s") of a series.
    fn matrix(t: &Figures, series: &str, letter: &str) -> Vec<Vec<f64>> {
        (1..=4).map(|i| (1..=4).map(|j| his(t, series, &format!("{letter}{i}{j}"))).collect()).collect()
    }

    /// Ours beside his: agreeing to his last printed digit (half a unit of
    /// it, and half again for the rounding of his own inputs), or not, and
    /// then the row must carry a note.
    fn beside(t: &Figures, series: &str, figure: &str, ours: f64) -> bool {
        let f = &t[&(series.to_string(), figure.to_string())];
        let decimals = f.printed.split('.').nth(1).map_or(0, str::len) as i32;
        let agrees = (ours - f.value).abs() <= 1.5 * 0.5 * 10f64.powi(-decimals);
        eprintln!("{series} {figure}: printed {}, recomputed {ours:.7}{}", f.printed,
            if agrees { String::new() } else { format!("  DIFFERS by {:+.7}: {}", ours - f.value, f.note) });
        assert!(agrees || !f.note.is_empty(), "{series} {figure}: no note for a difference");
        agrees
    }

    /// Each cell of a matrix beside his; the cells that differ.
    fn beside_matrix(t: &Figures, series: &str, letter: &str, ours: &[Vec<f64>]) -> Vec<String> {
        let mut differ = vec![];
        for i in 0..4 { for j in 0..4 {
            let f = format!("{letter}{}{}", i + 1, j + 1);
            if !beside(t, series, &f, ours[i][j]) { differ.push(f) }
        } }
        differ
    }

    #[test]
    fn table_i_as_printed() {
        assert!(DOCUMENTS.lines().any(|l| l.starts_with("fisher-1936\t")));
        let t = table();
        for s in SPECIES {
            assert_eq!(t[s].len(), 50, "{s}");
            // Every value printed to one decimal, in cm.
            for r in &t[s] { for v in r { assert!(((v * 10.0).round() - v * 10.0).abs() < 1e-9 && *v > 0.0) } }
        }
        // Spot checks against the page: the first and last rows of each
        // column (p. 180).
        assert_eq!(t["setosa"][0], [5.1, 3.5, 1.4, 0.2]);
        assert_eq!(t["setosa"][49], [5.0, 3.3, 1.4, 0.2]);
        assert_eq!(t["versicolor"][0], [7.0, 3.2, 4.7, 1.4]);
        assert_eq!(t["versicolor"][49], [5.7, 2.8, 4.1, 1.3]);
        assert_eq!(t["virginica"][0], [6.3, 3.3, 6.0, 2.5]);
        assert_eq!(t["virginica"][49], [5.9, 3.0, 5.1, 1.8]);
    }

    /// The comparison file quotes the canon's values as they are, and the
    /// circulating copies' as theirs; it changes nothing in the canon.
    #[test]
    fn circulating_copies_compared() {
        let t = table();
        let differences: Vec<Vec<&str>> = rows(CIRCULATING).collect();
        assert_eq!(differences.len(), 3);
        for f in &differences {
            assert_eq!(f.len(), 6, "{f:?}");
            let plant: usize = f[2].parse().unwrap();
            let column = COLUMNS.iter().position(|c| *c == f[3]).unwrap();
            let (printed, circulating): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
            assert_eq!(t[f[1]][plant - 1][column], printed, "{f:?}");
            assert_ne!(printed, circulating);
        }
    }

    #[test]
    fn every_figure_is_in_its_quote() {
        let t = figures();
        assert_eq!(t.len(), 184);
        for ((series, figure), f) in &t {
            // As printed: a raised decimal point, a typographic minus (in
            // an equation set apart from its figure by a space).
            let as_printed = f.printed.replace('.', "·").replace('-', "−");
            assert!(f.quote.replace("− ", "−").contains(&as_printed), "{series} {figure}: {as_printed} not in {}", f.quote);
        }
        // His Tables III, IV and VIII are symmetric, as printed.
        for (series, letter) in [("table3", "S"), ("table4", "s"), ("table8-virginica", "S"), ("table8-versicolor", "S"),
                                 ("table8-setosa", "S"), ("table8-4vi+ve-5se", "S")] {
            let m = matrix(&t, series, letter);
            for i in 0..4 { for j in 0..4 { assert_eq!(m[i][j], m[j][i], "{series} {i}{j}") } }
        }
    }

    /// §II–§V from his own printed intermediate figures, each step from the
    /// figures printed before it.
    #[test]
    fn two_species_from_his_figures() {
        let t = figures();
        let s = matrix(&t, "table3", "S");
        let d: Vec<f64> = (1..=4).map(|p| his(&t, "table2", &format!("d{p}"))).collect();
        // Table II: the differences are the means' (V − S).
        for p in 1..=4 {
            let (v, se) = (his(&t, "table2", &format!("versicolor{p}")), his(&t, "table2", &format!("setosa{p}")));
            assert!(beside(&t, "table2", &format!("d{p}"), v - se));
        }
        // Table IV, the reciprocal of Table III.
        let r = reciprocal(&s).unwrap();
        let differ = beside_matrix(&t, "table4", "s", &r);
        eprintln!("table4 from table3, differing: {differ:?}");
        // λ from his Table IV and his d's, as he did it (p. 182).
        let lambda = multiply(&matrix(&t, "table4", "s"), &d);
        for p in 0..4 { beside(&t, "p182", &format!("lambda{}", p + 1), lambda[p]); }
        // The compound with sepal length unity, from his printed λ.
        let printed_lambda: Vec<f64> = (1..=4).map(|p| his(&t, "p182", &format!("lambda{p}"))).collect();
        let x = unit_first(&printed_lambda);
        for p in 1..4 { beside(&t, "p182", &format!("X{}", p + 1), x[p]); }
        beside(&t, "p183", "multiplier", 1.0 / printed_lambda[0]);
        // X's means, from his printed coefficients and Table II's means.
        let xc = [1.0, his(&t, "p182", "X2"), his(&t, "p182", "X3"), his(&t, "p182", "X4")];
        let m = |sp: &str| -> Vec<f64> { (1..=4).map(|p| his(&t, "table2", &format!("{sp}{p}"))).collect() };
        let (xs, xv) = (compound(&xc, &m("setosa")), compound(&xc, &m("versicolor")));
        beside(&t, "p182", "X-setosa", xs);
        beside(&t, "p182", "X-versicolor", xv);
        beside(&t, "p182", "D", his(&t, "p182", "X-setosa") - his(&t, "p182", "X-versicolor"));
        // The rows Σ S_pq λ_q, and S, as he laid them out.
        let rows = multiply(&s, &xc);
        for p in 0..4 { beside(&t, "p182", &format!("row{}", p + 1), rows[p]); }
        // Rows 2–4 agree; row 1 from its own printed terms is −29.8548, not
        // his −29·8508: his arithmetic, 0.004 off.
        assert!(!beside(&t, "p182", "row1", rows[0]) && (rows[0] + 29.8548).abs() < 5e-5);
        let printed_rows: Vec<f64> = (1..=4).map(|p| his(&t, "p182", &format!("row{p}"))).collect();
        // S from his printed rows, the slip in row 1 included, is his S.
        assert!(beside(&t, "p182", "S", compound(&xc, &printed_rows)));
        // Variances and standard errors from his S and D.
        let (ss, dd) = (his(&t, "p182", "S"), his(&t, "p182", "D"));
        let variance = ss / 95.0;
        beside(&t, "p182", "variance", variance);
        beside(&t, "p182", "sd", variance.sqrt());
        beside(&t, "p182", "sd-pair", (2.0 * variance).sqrt());
        beside(&t, "p182", "se-means", (variance / 25.0).sqrt());
        // §III: half the difference over the standard deviation.
        let ratio = dd / 2.0 / his(&t, "p182", "sd");
        beside(&t, "p183", "ratio", ratio);
        // His interpolation between the two table entries, as he reads them.
        let f = log_interpolate((his(&t, "p183", "x-five-in-a-million"), 5e-6),
            (his(&t, "p183", "x-once-in-two-million"), 0.5e-6), his(&t, "p183", "ratio"));
        assert!(beside(&t, "p183", "frequency-per-million", f * 1e6));
        // His table's entries are two-sided: 4·89164 is exceeded once in a
        // million, 5·32672 once in ten million, either way. One way, the
        // way a plant is misclassified, half that: 0.5 and 0.05 per
        // million, not five and one-half. Read so, his interpolation gives
        // 0.279 per million, ten times fewer than his 2·79; the exact
        // tail at 5·0018 is 0.284 per million (ours, below). "Less than
        // three per million" holds either way.
        let one_way = log_interpolate((his(&t, "p183", "x-five-in-a-million"), 0.5e-6),
            (his(&t, "p183", "x-once-in-two-million"), 0.05e-6), his(&t, "p183", "ratio"));
        let exact = normal_upper_tail(his(&t, "p183", "ratio"));
        eprintln!("one way: interpolated {:.4} per million, exact {:.4}", one_way * 1e6, exact * 1e6);
        assert!((one_way * 1e6 - 0.279).abs() < 5e-4 && (exact * 1e6 - 0.284).abs() < 5e-4);
        // Table V: between 25D², within S.
        let a = analysis_of_variance(50, 50, 4, dd, ss);
        assert_eq!((a.between_df, a.within_df, a.total_df()), (4, 95, 99));
        beside(&t, "table5", "between", a.between);
        beside(&t, "table5", "within", a.within);
        beside(&t, "table5", "total", his(&t, "table5", "between") + his(&t, "table5", "within"));
        beside(&t, "p183", "within-percent", 100.0 * his(&t, "table5", "within") / his(&t, "table5", "total"));
        beside(&t, "p183", "between-percent", 100.0 * his(&t, "table5", "between") / his(&t, "table5", "total"));
        // Table VI, the crude compound: D = S = Σλd, from his λ and d.
        let crude = compound(&printed_lambda, &d);
        beside(&t, "table6", "within", crude);
        let d6 = his(&t, "table6", "within");
        let a6 = analysis_of_variance(50, 50, 4, d6, d6);
        beside(&t, "table6", "between", a6.between);
        beside(&t, "table6", "total", a6.total());
        // S = D for the crude compound: λ'Sλ from Table III and his λ is
        // 1.053406, and 25 × 1.053406² is his 27·74160; his printed D,
        // 1·05341, gives 27.74182. He squared the unrounded D.
        let crude_s = sum_of_squares(&printed_lambda, &s);
        assert!((crude_s - 1.053406).abs() < 5e-7 && (25.0 * crude_s * crude_s - his(&t, "table6", "between")).abs() < 2e-5);
        assert!(!beside(&t, "table6", "between", a6.between));
        // 1/(1 + 25D) is the within proportion, "(3·6 per cent.)", his
        // 3·6583 cut short.
        assert!((100.0 / (1.0 + 25.0 * d6) - his(&t, "p183", "within-percent")).abs() < 5e-4);
        // Table VII.
        let a7 = regression_analogy(50, 50, 4, d6);
        beside(&t, "table7", "regression", a7.between);
        beside(&t, "table7", "remainder", a7.within);
        beside(&t, "table7", "total", a7.total());
        // §V: z, the same from each of Tables V, VI and VII, his figures.
        let printed = |series: &str, b: &str, w: &str| Analysis {
            between_df: 4, between: his(&t, series, b), within_df: 95, within: his(&t, series, w) };
        for (name, a) in [("V", printed("table5", "between", "within")), ("VI", printed("table6", "between", "within")),
                          ("VII", printed("table7", "regression", "remainder"))] {
            eprintln!("z from Table {name}: {:.5}", z(&a));
        }
        let by_formula = 0.5 * (95f64.ln() - 4f64.ln() + 25f64.ln() + d6.ln());
        beside(&t, "p185", "z", by_formula);
    }

    /// §II–§V again, every figure from Table I.
    #[test]
    fn two_species_from_table_i() {
        let (t, iris) = (figures(), table());
        let (setosa, versicolor) = (&iris["setosa"], &iris["versicolor"]);
        let (ms, mv) = (means(setosa), means(versicolor));
        for p in 0..4 {
            beside(&t, "table2", &format!("setosa{}", p + 1), ms[p]);
            beside(&t, "table2", &format!("versicolor{}", p + 1), mv[p]);
        }
        let d = differences(&mv, &ms);
        let (ss, sv) = (sums_of_squares_and_products(setosa), sums_of_squares_and_products(versicolor));
        let s = weighted_sums(&[(1.0, &ss), (1.0, &sv)]);
        assert!(beside_matrix(&t, "table3", "S", &s).is_empty());
        let differ = beside_matrix(&t, "table4", "s", &reciprocal(&s).unwrap());
        eprintln!("table4 from table I, differing: {differ:?}");
        let lambda = coefficients(&s, &d).unwrap();
        for p in 0..4 { beside(&t, "p182", &format!("lambda{}", p + 1), lambda[p]); }
        let x = unit_first(&lambda);
        for p in 1..4 { beside(&t, "p182", &format!("X{}", p + 1), x[p]); }
        beside(&t, "p183", "multiplier", 1.0 / lambda[0]);
        let (xs, xv) = (compound(&x, &ms), compound(&x, &mv));
        beside(&t, "p182", "X-setosa", xs);
        beside(&t, "p182", "X-versicolor", xv);
        beside(&t, "p182", "D", xs - xv);
        let rows = multiply(&s, &x);
        for p in 0..4 { beside(&t, "p182", &format!("row{}", p + 1), rows[p]); }
        let sx = sum_of_squares(&x, &s);
        beside(&t, "p182", "S", sx);
        // The compound's own within-species sum of squares, plant by plant,
        // is the same S.
        let direct: f64 = [setosa, versicolor].iter().map(|sample| {
            let v: Vec<f64> = sample.iter().map(|r| compound(&x, r)).collect();
            let m = v.iter().sum::<f64>() / v.len() as f64;
            v.iter().map(|y| (y - m).powi(2)).sum::<f64>()
        }).sum();
        assert!((direct - sx).abs() < 1e-9 * sx);
        let variance = sx / 95.0;
        beside(&t, "p182", "variance", variance);
        beside(&t, "p182", "sd", variance.sqrt());
        beside(&t, "p183", "ratio", (xs - xv) / 2.0 / variance.sqrt());
        let a = analysis_of_variance(50, 50, 4, xs - xv, sx);
        beside(&t, "table5", "between", a.between);
        beside(&t, "table5", "total", a.total());
        let crude = compound(&lambda, &d);
        assert!((crude - sum_of_squares(&lambda, &s)).abs() < 1e-12, "S = Σλd = D");
        beside(&t, "table6", "within", crude);
        let a6 = analysis_of_variance(50, 50, 4, crude, crude);
        beside(&t, "table6", "between", a6.between);
        beside(&t, "table6", "total", a6.total());
        let a7 = regression_analogy(50, 50, 4, crude);
        beside(&t, "table7", "regression", a7.between);
        beside(&t, "table7", "remainder", a7.within);
        // z is the same from Tables V, VI and VII.
        let zs = [z(&a), z(&a6), z(&a7)];
        eprintln!("z from Table I: {zs:?}");
        assert!((zs[0] - zs[1]).abs() < 1e-9 && (zs[1] - zs[2]).abs() < 1e-9);
        beside(&t, "p185", "z", zs[0]);
    }

    /// §IV: the analogy is exact. y = ½ for versicolor and −½ for setosa
    /// (n2/(n1 + n2) and −n1/(n1 + n2)), regressed by least squares on the
    /// four measurements and a constant: the coefficients are λ' =
    /// 25λ/(1 + 25D), the residual sum of squares Table VII's remainder,
    /// R² = 25D/(1 + 25D).
    #[test]
    fn partial_regression_analogy() {
        let iris = table();
        let (setosa, versicolor) = (&iris["setosa"], &iris["versicolor"]);
        let s = weighted_sums(&[(1.0, &sums_of_squares_and_products(setosa)), (1.0, &sums_of_squares_and_products(versicolor))]);
        let d = differences(&means(versicolor), &means(setosa));
        let lambda = coefficients(&s, &d).unwrap();
        let dd = compound(&lambda, &d);
        let (mut x, mut y) = (vec![], vec![]);
        for (sample, value) in [(versicolor, 0.5), (setosa, -0.5)] {
            for r in sample.iter() { x.push([vec![1.0], r.clone()].concat()); y.push(value) }
        }
        let fit = crate::regression::least_squares(&x, &y, 0.0).unwrap();
        for p in 0..4 {
            let expected = 25.0 * lambda[p] / (1.0 + 25.0 * dd);
            assert!((fit.coefficients[p + 1] - expected).abs() < 1e-9, "{p}: {} {expected}", fit.coefficients[p + 1]);
        }
        let fitted: Vec<f64> = x.iter().map(|r| compound(&fit.coefficients, r)).collect();
        let residual: f64 = fitted.iter().zip(&y).map(|(f, v)| (v - f).powi(2)).sum();
        let a7 = regression_analogy(50, 50, 4, dd);
        assert!((residual - a7.within).abs() < 1e-9);
        let total: f64 = y.iter().map(|v| v * v).sum();
        assert!((total - 25.0).abs() < 1e-12);
        assert!((1.0 - residual / total - multiple_correlation_squared(50, 50, dd)).abs() < 1e-9);
    }

    /// §VI from his printed Table VIII: the three-species compound and its
    /// means and variances (Table IX), and his test of the 2 : 1 ratio.
    #[test]
    fn three_species_from_his_figures() {
        let t = figures();
        let block = |b: &str| -> (Vec<f64>, Vec<Vec<f64>>) {
            ((1..=4).map(|p| his(&t, b, &format!("m{p}"))).collect(), matrix(&t, b, "S"))
        };
        let (vi, ve, se) = (block("table8-virginica"), block("table8-versicolor"), block("table8-setosa"));
        // Table VIII's combined block: means 4vi + ve − 5se, S's by 16, 1, 25.
        let m = weighted_means(&[(4.0, &vi.0), (1.0, &ve.0), (-5.0, &se.0)]);
        for p in 0..4 { beside(&t, "table8-4vi+ve-5se", &format!("m{}", p + 1), m[p]); }
        let s = weighted_sums(&[(16.0, &vi.1), (1.0, &ve.1), (25.0, &se.1)]);
        assert!(beside_matrix(&t, "table8-4vi+ve-5se", "S", &s).is_empty());
        // Table III is setosa's and versicolor's S's added.
        let s3 = weighted_sums(&[(1.0, &se.1), (1.0, &ve.1)]);
        assert!(beside_matrix(&t, "table3", "S", &s3).is_empty());
        // The coefficients, ×100, from his printed combined block.
        let lambda = coefficients(&matrix(&t, "table8-4vi+ve-5se", "S"),
            &(1..=4).map(|p| his(&t, "table8-4vi+ve-5se", &format!("m{p}"))).collect::<Vec<_>>()).unwrap();
        for p in 0..4 { beside(&t, "p186", &format!("lambda{}", p + 1), 100.0 * lambda[p]); }
        // Table IX from his printed coefficients and Table VIII's blocks.
        let c: Vec<f64> = (1..=4).map(|p| his(&t, "p186", &format!("lambda{p}"))).collect();
        for (name, (mean, ss)) in [("virginica", &vi), ("versicolor", &ve), ("setosa", &se)] {
            beside(&t, "table9", &format!("mean-{name}"), compound(&c, mean));
            beside(&t, "table9", &format!("ss-{name}"), sum_of_squares(&c, ss));
            beside(&t, "table9", &format!("ms-{name}"), his(&t, "table9", &format!("ss-{name}")) / 49.0);
            beside(&t, "table9", &format!("sd-{name}"), his(&t, "table9", &format!("ms-{name}")).sqrt());
        }
        hybrid_test(&t, |s| his(&t, "table9", s));
    }

    /// §VI's test on Table IX: the differences, the discrepancy 2vi − 3ve +
    /// se from the 2 : 1 ratio, its variance (4, 9, 1 times the species'
    /// mean squares, over 50) and standard error, and with 48 for 49.
    fn hybrid_test(t: &Figures, ix: impl Fn(&str) -> f64) {
        let (vi, ve, se) = (ix("mean-virginica"), ix("mean-versicolor"), ix("mean-setosa"));
        beside(t, "p187", "setosa-versicolor", ve - se);
        beside(t, "p187", "versicolor-virginica", vi - ve);
        let discrepancy = 2.0 * vi - 3.0 * ve + se;
        eprintln!("2vi − 3ve + se = {discrepancy:.5} (printed without its sign)");
        beside(t, "p187", "discrepancy", discrepancy.abs());
        beside(t, "p187", "discrepancy-rounded", discrepancy.abs());
        let variance = (4.0 * ix("ms-virginica") + 9.0 * ix("ms-versicolor") + ix("ms-setosa")) / 50.0;
        beside(t, "p187", "variance", variance);
        beside(t, "p187", "se", variance.sqrt());
        beside(t, "p187", "se-48", (variance * 49.0 / 48.0).sqrt());
        // "less than four times the standard deviation of each species",
        // and the discrepancy "somewhat exceeds its standard error".
        assert!(vi - ve < 4.0 * ix("sd-virginica").min(ix("sd-versicolor")));
        assert!(discrepancy.abs() > variance.sqrt() && discrepancy.abs() < 2.0 * variance.sqrt());
    }

    /// §VI from Table I.
    #[test]
    fn three_species_from_table_i() {
        let (t, iris) = (figures(), table());
        let blocks: Vec<(Vec<f64>, Vec<Vec<f64>>)> = ["virginica", "versicolor", "setosa"].iter()
            .map(|s| (means(&iris[s]), sums_of_squares_and_products(&iris[s]))).collect();
        let mut differ = vec![];
        for (name, (m, s)) in ["table8-virginica", "table8-versicolor", "table8-setosa"].iter().zip(&blocks) {
            for p in 0..4 { if !beside(&t, name, &format!("m{}", p + 1), m[p]) { differ.push(format!("{name} m{}", p + 1)) } }
            differ.extend(beside_matrix(&t, name, "S", s).into_iter().map(|f| format!("{name} {f}")));
        }
        let (vi, ve, se) = (&blocks[0], &blocks[1], &blocks[2]);
        let m = weighted_means(&[(4.0, &vi.0), (1.0, &ve.0), (-5.0, &se.0)]);
        let s = weighted_sums(&[(16.0, &vi.1), (1.0, &ve.1), (25.0, &se.1)]);
        for p in 0..4 { beside(&t, "table8-4vi+ve-5se", &format!("m{}", p + 1), m[p]); }
        differ.extend(beside_matrix(&t, "table8-4vi+ve-5se", "S", &s));
        eprintln!("table8 from table I, differing: {differ:?}");
        let lambda: Vec<f64> = coefficients(&s, &m).unwrap().iter().map(|l| 100.0 * l).collect();
        for p in 0..4 { beside(&t, "p186", &format!("lambda{}", p + 1), lambda[p]); }
        // Table IX: the compound plant by plant.
        let mut ix = HashMap::new();
        for (name, sample) in [("virginica", &iris["virginica"]), ("versicolor", &iris["versicolor"]), ("setosa", &iris["setosa"])] {
            let v: Vec<f64> = sample.iter().map(|r| compound(&lambda, r)).collect();
            let mean = v.iter().sum::<f64>() / 50.0;
            let ss: f64 = v.iter().map(|y| (y - mean).powi(2)).sum();
            for (k, x) in [("mean", mean), ("ss", ss), ("ms", ss / 49.0), ("sd", (ss / 49.0).sqrt())] {
                beside(&t, "table9", &format!("{k}-{name}"), x);
                ix.insert(format!("{k}-{name}"), x);
            }
        }
        hybrid_test(&t, |s| ix[s]);
    }
}

/// Ours, not the paper's: the matrix form against his, and how well the
/// discriminant classifies his plants.
#[cfg(test)]
mod tests {
    use super::*;

    fn iris() -> Vec<Vec<Vec<f64>>> {
        let mut t = vec![vec![], vec![], vec![]];
        for l in include_str!("../data/fisher_1936.tsv").lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = l.split('\t').collect();
            let k = ["setosa", "versicolor", "virginica"].iter().position(|s| *s == f[0]).unwrap();
            t[k].push(f[2..6].iter().map(|v| v.parse().unwrap()).collect());
        }
        t
    }

    /// S_W⁻¹(μ1 − μ2) is 98 λ: equations (1) divided by the degrees of
    /// freedom.
    #[test]
    fn matrix_form_is_his_lambda() {
        let t = iris();
        let (setosa, versicolor) = (&t[0], &t[1]);
        let s = weighted_sums(&[(1.0, &sums_of_squares_and_products(setosa)), (1.0, &sums_of_squares_and_products(versicolor))]);
        let lambda = coefficients(&s, &differences(&means(versicolor), &means(setosa))).unwrap();
        let w = direction(&pooled_covariance(&[setosa, versicolor]), &means(versicolor), &means(setosa)).unwrap();
        for p in 0..4 { assert!((w[p] - 98.0 * lambda[p]).abs() < 1e-9, "{p}") }
        // It maximizes D²/S: any other direction does worse.
        let ratio = |l: &[f64]| { let d = compound(l, &differences(&means(versicolor), &means(setosa))); d * d / sum_of_squares(l, &s) };
        let best = ratio(&w);
        for k in 0..4 {
            let mut v = w.clone();
            v[k] *= 1.1;
            assert!(ratio(&v) < best);
        }
    }

    /// The two species of §II are separated completely on his compound:
    /// every plant on its own side of the midpoint of the means.
    #[test]
    fn two_species_classified() {
        let t = iris();
        let (setosa, versicolor) = (&t[0], &t[1]);
        let s = weighted_sums(&[(1.0, &sums_of_squares_and_products(setosa)), (1.0, &sums_of_squares_and_products(versicolor))]);
        let x = unit_first(&coefficients(&s, &differences(&means(versicolor), &means(setosa))).unwrap());
        let (xs, xv) = (compound(&x, &means(setosa)), compound(&x, &means(versicolor)));
        let mid = (xs + xv) / 2.0;
        let right = setosa.iter().filter(|r| compound(&x, r) > mid).count()
            + versicolor.iter().filter(|r| compound(&x, r) < mid).count();
        let gap = setosa.iter().map(|r| compound(&x, r)).fold(f64::INFINITY, f64::min)
            - versicolor.iter().map(|r| compound(&x, r)).fold(f64::NEG_INFINITY, f64::max);
        eprintln!("setosa against versicolor: {right}/100 right; least setosa X less greatest versicolor X: {gap:.3} cm");
        assert_eq!(right, 100);
        assert!(gap > 0.0);
    }

    /// The three species: linear discriminant analysis on the pooled
    /// covariance (all 150 plants, in sample), and his single §VI compound
    /// with each plant given to the species whose mean on it is nearest.
    #[test]
    fn three_species_classified() {
        let t = iris();
        let samples: Vec<&[Vec<f64>]> = t.iter().map(|s| s.as_slice()).collect();
        let inv = reciprocal(&pooled_covariance(&samples)).unwrap();
        let mu: Vec<Vec<f64>> = t.iter().map(|s| means(s)).collect();
        let mut wrong = vec![];
        for (k, s) in t.iter().enumerate() {
            for (i, r) in s.iter().enumerate() { if nearest(&inv, &mu, r) != k { wrong.push((k, i + 1)) } }
        }
        eprintln!("LDA, three species, in sample: {}/150 right; wrong (species, plant): {wrong:?}", 150 - wrong.len());
        assert_eq!(wrong.len(), 3);
        // Leave one out: each plant classified by the means and covariance
        // of the other 149.
        let mut wrong_loo = 0;
        for k in 0..3 { for i in 0..50 {
            let rest: Vec<Vec<Vec<f64>>> = (0..3).map(|g| t[g].iter().enumerate().filter(|(j, _)| g != k || *j != i).map(|(_, r)| r.clone()).collect()).collect();
            let samples: Vec<&[Vec<f64>]> = rest.iter().map(|s| s.as_slice()).collect();
            let inv = reciprocal(&pooled_covariance(&samples)).unwrap();
            let mu: Vec<Vec<f64>> = rest.iter().map(|s| means(s)).collect();
            if nearest(&inv, &mu, &t[k][i]) != k { wrong_loo += 1 }
        } }
        eprintln!("LDA, three species, leave one out: {}/150 right", 150 - wrong_loo);
        assert_eq!(wrong_loo, 3);
        // His §VI compound alone, a single number per plant.
        let (vi, ve, se) = (&t[2], &t[1], &t[0]);
        let m = weighted_means(&[(4.0, &means(vi)), (1.0, &means(ve)), (-5.0, &means(se))]);
        let s = weighted_sums(&[(16.0, &sums_of_squares_and_products(vi)), (1.0, &sums_of_squares_and_products(ve)),
                                (25.0, &sums_of_squares_and_products(se))]);
        let c = coefficients(&s, &m).unwrap();
        let centres: Vec<f64> = t.iter().map(|s| compound(&c, &means(s))).collect();
        let mut right = 0;
        for (k, s) in t.iter().enumerate() {
            for r in s {
                let x = compound(&c, r);
                let g = (0..3).min_by(|&a, &b| (x - centres[a]).abs().total_cmp(&(x - centres[b]).abs())).unwrap();
                if g == k { right += 1 }
            }
        }
        eprintln!("His §VI compound, nearest species mean: {right}/150 right");
        assert_eq!(right, 148);
    }

    /// The normal tail against the values Fisher's table gives (two-sided:
    /// 4·89164 exceeded once in a million in either direction, 5·32672
    /// once in ten million), and at his ratio 5·0018.
    #[test]
    fn normal_upper_tail_as_tabled() {
        assert!((normal_upper_tail(0.0) - 0.5).abs() < 1e-15);
        assert!((normal_upper_tail(1.959964) - 0.025).abs() < 1e-8);
        assert!((2.0 * normal_upper_tail(4.89164) / 1e-6 - 1.0).abs() < 1e-4);
        assert!((2.0 * normal_upper_tail(5.32672) / 1e-7 - 1.0).abs() < 1e-4);
        // Both sides of the switch at 2: Q(2) and Q(3) to the last digit
        // tabled (Abramowitz and Stegun, 26.2), and the series just below
        // 2 a density's step from the fraction at 2.
        assert!((normal_upper_tail(2.0) - 0.022750131948179).abs() < 1e-15);
        assert!((normal_upper_tail(3.0) - 0.001349898031630).abs() < 1e-15);
        let step = 1e-7 * (-2.0f64).exp() / (2.0 * std::f64::consts::PI).sqrt();
        assert!((normal_upper_tail(2.0 - 1e-7) - normal_upper_tail(2.0) - step).abs() < 1e-13);
        eprintln!("P(Z > 5.0018) = {:.4e}", normal_upper_tail(5.0018));
    }
}

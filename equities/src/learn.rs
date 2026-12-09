//! Learners in Rust, at parity with the ones Apple's Create ML offers, so
//! the two can be measured against each other on the same rows, on the
//! same device: least squares (MLLinearRegressor), logistic regression
//! (MLLogisticRegressionClassifier) and gradient-boosted trees
//! (MLBoostedTreeRegressor and Classifier, XGBoost's kind; here
//! forust-ml, pure Rust). One call fits on the training rows and predicts
//! the test rows: a value for a regression, the chance of the positive
//! class for a classifier. And a synthetic table (Friedman's first, 1991)
//! of any size, to time them.

use forust_ml::{GradientBooster, Matrix};
use forust_ml::objective::ObjectiveType;

/// Which learner, and its settings.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Learner {
    /// Least squares, with a constant (stats::least_squares).
    Linear,
    /// Logistic regression, with a constant, by Newton's method.
    Logistic,
    /// Gradient-boosted trees: `classify` for log loss (the chance of the
    /// positive class), else squared loss.
    BoostedTrees { rounds: u32, depth: u32, learning_rate: f64, classify: bool },
}

/// `train_x` rows of features (each the same length), `train_y` targets
/// (0 or 1 for a classifier); the predictions for `test_x`. Empty when it
/// can't be fitted (too few rows, a singular system).
#[uniffi::export]
pub fn fit_predict(learner: Learner, train_x: Vec<Vec<f64>>, train_y: Vec<f64>, test_x: Vec<Vec<f64>>) -> Vec<f64> {
    match learner {
        Learner::Linear => {
            let x: Vec<Vec<f64>> = train_x.iter().map(|r| with_constant(r)).collect();
            let Some(fit) = stats::regression::least_squares(&x, &train_y, 0.0) else { return vec![] };
            test_x.iter().map(|r| dot(&fit.coefficients, &with_constant(r))).collect()
        }
        Learner::Logistic => {
            let Some(beta) = logistic(&train_x, &train_y) else { return vec![] };
            test_x.iter().map(|r| sigmoid(dot(&beta, &with_constant(r)))).collect()
        }
        Learner::BoostedTrees { rounds, depth, learning_rate, classify } => {
            let k = train_x.first().map(|r| r.len()).unwrap_or(0);
            if k == 0 || train_x.len() < 2 { return vec![] }
            let mut model = GradientBooster::default()
                .set_objective_type(if classify { ObjectiveType::LogLoss } else { ObjectiveType::SquaredLoss })
                .set_iterations(rounds as usize)
                .set_learning_rate(learning_rate as f32)
                .set_max_depth(depth as usize)
                .set_min_leaf_weight(1.0)
                .set_initialize_base_score(true)
                .set_seed(42);
            let (x, tx) = (column_major(&train_x, k), column_major(&test_x, k));
            if model.fit_unweighted(&Matrix::new(&x, train_x.len(), k), &train_y, None).is_err() { return vec![] }
            let p = model.predict(&Matrix::new(&tx, test_x.len(), k), true);
            if classify { p.into_iter().map(sigmoid).collect() } else { p }
        }
    }
}

fn with_constant(r: &[f64]) -> Vec<f64> { std::iter::once(1.0).chain(r.iter().copied()).collect() }
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn sigmoid(z: f64) -> f64 { 1.0 / (1.0 + (-z).exp()) }

fn column_major(rows: &[Vec<f64>], k: usize) -> Vec<f64> {
    (0..k).flat_map(|j| rows.iter().map(move |r| r[j])).collect()
}

/// Logistic regression by Newton's method (iteratively reweighted least
/// squares), with a small ridge so separable data doesn't diverge.
fn logistic(x: &[Vec<f64>], y: &[f64]) -> Option<Vec<f64>> {
    let rows: Vec<Vec<f64>> = x.iter().map(|r| with_constant(r)).collect();
    let k = rows.first()?.len();
    if rows.len() <= k { return None }
    let mut beta = vec![0.0; k];
    for _ in 0..50 {
        // Gradient and Hessian of the log likelihood, less the ridge.
        let mut g = vec![0.0; k];
        let mut h = vec![vec![0.0; k]; k];
        for (r, yi) in rows.iter().zip(y) {
            let p = sigmoid(dot(&beta, r));
            let w = (p * (1.0 - p)).max(1e-9);
            for i in 0..k {
                g[i] += (yi - p) * r[i];
                for j in 0..k { h[i][j] += w * r[i] * r[j] }
            }
        }
        for i in 0..k { g[i] -= 1e-4 * beta[i]; h[i][i] += 1e-4 }
        let step = solve(h, g)?;
        let size: f64 = step.iter().map(|s| s * s).sum::<f64>().sqrt();
        for i in 0..k { beta[i] += step[i] }
        if size < 1e-8 { break }
    }
    Some(beta)
}

/// `a x = b`, by Gauss-Jordan elimination with partial pivoting.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-14 { return None }
        a.swap(c, p);
        b.swap(c, p);
        for r in 0..n {
            if r != c {
                let f = a[r][c] / a[c][c];
                for j in c..n { a[r][j] -= f * a[c][j] }
                b[r] -= f * b[c];
            }
        }
    }
    Some((0..n).map(|i| b[i] / a[i][i]).collect())
}

/// Friedman's first benchmark (Friedman 1991; Breiman 1996): ten features
/// uniform on [0, 1], five of which matter, y = 10 sin(π x₁ x₂) + 20 (x₃ −
/// ½)² + 10 x₄ + 5 x₅ + noise (standard normal). Rows by a seeded
/// generator, so every device makes the same table. With `classify`, the
/// label is y above its median (14.4).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Table {
    pub x: Vec<Vec<f64>>,
    pub y: Vec<f64>,
}

#[uniffi::export]
pub fn friedman(rows: u32, seed: u64, classify: bool) -> Table {
    let mut s = seed.max(1);
    let mut next = move || {
        // xorshift64*: enough for a benchmark table.
        s ^= s >> 12; s ^= s << 25; s ^= s >> 27;
        (s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for _ in 0..rows {
        let r: Vec<f64> = (0..10).map(|_| next()).collect();
        // A standard normal, Box–Muller.
        let noise = (-2.0 * next().max(1e-12).ln()).sqrt() * (2.0 * std::f64::consts::PI * next()).cos();
        let v = 10.0 * (std::f64::consts::PI * r[0] * r[1]).sin() + 20.0 * (r[2] - 0.5).powi(2) + 10.0 * r[3] + 5.0 * r[4] + noise;
        y.push(if classify { (v > 14.4) as u8 as f64 } else { v });
        x.push(r);
    }
    Table { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rmse(p: &[f64], y: &[f64]) -> f64 { (p.iter().zip(y).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / y.len() as f64).sqrt() }

    #[test]
    fn the_three_on_friedman() {
        let train = friedman(2_000, 7, false);
        let test = friedman(500, 8, false);
        let linear = fit_predict(Learner::Linear, train.x.clone(), train.y.clone(), test.x.clone());
        let trees = fit_predict(Learner::BoostedTrees { rounds: 200, depth: 4, learning_rate: 0.1, classify: false }, train.x.clone(), train.y.clone(), test.x.clone());
        // Linear can't bend to sin and the square: about 2.6; trees about 1.3.
        let (l, t) = (rmse(&linear, &test.y), rmse(&trees, &test.y));
        assert!(l > 2.0 && l < 3.2, "linear {}", l);
        assert!(t < 1.8, "trees {}", t);
        // Classification: the chance of y above its median.
        let ctrain = friedman(2_000, 9, true);
        let ctest = friedman(500, 10, true);
        let p = fit_predict(Learner::Logistic, ctrain.x, ctrain.y, ctest.x);
        let right = p.iter().zip(&ctest.y).filter(|(p, y)| (**p > 0.5) == (**y > 0.5)).count();
        assert!(right as f64 / 500.0 > 0.8, "{}", right);
    }
}

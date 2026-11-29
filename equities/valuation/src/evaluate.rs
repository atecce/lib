//! How close a model's values come to market values (MODELS.md, "How to
//! judge them"): on logs, so a company of $1bn and one of $1tn count alike.

use crate::median;

/// One model's errors over a set of companies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    /// Companies it valued.
    pub n: usize,
    /// The typical error, as a factor: exp of the median |log(market / model)|.
    /// ×1.5 is a value off by half again or by a third.
    pub typical: f64,
    /// The median log(market / model): above zero, the market pays more than
    /// the model says (a biased model, not just a noisy one).
    pub bias: f64,
    /// Shares of companies within 15% and 25% of their market value.
    pub within_15: f64,
    pub within_25: f64,
    /// R² of log price-to-book: how much of the spread in what the market
    /// pays per dollar of book the model explains (below zero, less than
    /// calling every company average). On price-to-book rather than market
    /// value so size alone can't make it look good.
    pub r2: f64,
}

/// Scores the companies a model valued: (market value, model value, book).
pub fn score(rows: &[(f64, f64, f64)]) -> Option<Score> {
    let rows: Vec<&(f64, f64, f64)> = rows.iter().filter(|(m, v, b)| *m > 0.0 && *v > 0.0 && *b > 0.0).collect();
    if rows.is_empty() {
        return None;
    }
    let errors: Vec<f64> = rows.iter().map(|(m, v, _)| (m / v).ln()).collect();
    let log_pb: Vec<f64> = rows.iter().map(|(m, _, b)| (m / b).ln()).collect();
    let mean = log_pb.iter().sum::<f64>() / log_pb.len() as f64;
    let total: f64 = log_pb.iter().map(|x| (x - mean).powi(2)).sum();
    let residual: f64 = errors.iter().map(|e| e * e).sum();
    let n = rows.len();
    let within = |limit: f64| errors.iter().filter(|e| e.abs() < limit.ln_1p()).count() as f64 / n as f64;
    Some(Score {
        n,
        typical: median(errors.iter().map(|e| e.abs()).collect())?.exp(),
        bias: median(errors.clone())?,
        within_15: within(0.15),
        within_25: within(0.25),
        r2: if total > 0.0 { 1.0 - residual / total } else { f64::NAN },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_perfect_model_scores_perfectly() {
        let rows = [(100.0, 100.0, 50.0), (30.0, 30.0, 20.0), (8.0, 8.0, 10.0)];
        let s = score(&rows).unwrap();
        assert_eq!((s.n, s.typical, s.bias, s.within_25, s.r2), (3, 1.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn a_model_off_by_half_is_typically_off_by_two() {
        let rows = [(100.0, 50.0, 50.0), (30.0, 15.0, 20.0), (8.0, 4.0, 10.0)];
        let s = score(&rows).unwrap();
        assert!((s.typical - 2.0).abs() < 1e-12 && (s.bias - 2f64.ln()).abs() < 1e-12);
        assert_eq!(s.within_25, 0.0);
    }
}

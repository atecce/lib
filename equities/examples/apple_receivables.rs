//! Does what Apple's assemblers owe it (vendor non-trade receivables) say
//! where its operating margin goes next quarter? Each quarter's margin
//! change on the year before, from this quarter's (its margin change,
//! revenue growth, the receivables' growth and their share of revenue,
//! and the next quarter's season, three columns beside the constant), fitted by least squares and by
//! boosted trees (lib's learn), with the receivables and without, judged
//! on the last eight quarters.
//!
//!     cargo run --release -p equities --example apple_receivables -- aapl.csv
//!
//! aapl.csv: quarter end, revenue, operating income, vendor non-trade
//! receivables, one quarter a line.

use equities::learn::{fit_predict, Learner};

fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).expect("aapl.csv")).unwrap();
    let q: Vec<(u32, f64, f64, f64)> = text.lines().filter_map(|l| {
        let f: Vec<&str> = l.split(',').collect();
        Some((f.first()?.split('-').nth(1)?.parse().ok()?, f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?, f.get(3)?.parse().ok()?))
    }).collect();
    let margin = |i: usize| q[i].2 / q[i].1;
    let (mut with, mut without, mut y) = (Vec::new(), Vec::new(), Vec::new());
    for i in 4..q.len() - 1 {
        let season: Vec<f64> = (1..4).map(|s| (((q[i + 1].0 + 2) / 3) % 4 == s) as u8 as f64).collect();
        let base = vec![margin(i) - margin(i - 4), q[i].1 / q[i - 4].1 - 1.0];
        let receivables = vec![q[i].3 / q[i - 4].3 - 1.0, q[i].3 / q[i].1];
        without.push([base.clone(), season.clone()].concat());
        with.push([base, receivables, season].concat());
        y.push(margin(i + 1) - margin(i - 3));
    }
    let (n, cut) = (y.len(), y.len() - 8);
    let score = |x: &[Vec<f64>], learner: Learner| {
        let p = fit_predict(learner, x[..cut].to_vec(), y[..cut].to_vec(), x[cut..].to_vec());
        100.0 * p.iter().zip(&y[cut..]).map(|(a, b)| (a - b).abs()).sum::<f64>() / p.len().max(1) as f64
    };
    let trees = || Learner::BoostedTrees { rounds: 60, depth: 2, learning_rate: 0.1, classify: false };
    println!("{} quarters, the last 8 held out; mean absolute error of next quarter's margin change, in points", n);
    println!("  linear, without the receivables: {:.2}", score(&without, Learner::Linear));
    println!("  linear, with them:               {:.2}", score(&with, Learner::Linear));
    println!("  trees, without:                  {:.2}", score(&without, trees()));
    println!("  trees, with:                     {:.2}", score(&with, trees()));
    let naive = 100.0 * (cut..n).map(|i| (y[i] - without[i][0]).abs()).sum::<f64>() / 8.0;
    println!("  the same change as this quarter: {:.2}", naive);
}

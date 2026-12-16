//! Rust's learners timed on Friedman's table at several sizes, and the
//! tables written out for Create ML's run on the same rows
//! (learn_bench.swift, beside the output).
//!
//!     cargo run --release -p equities --example learn_bench -- DIR

use std::time::Instant;

use equities::learn::{fit_predict, friedman, Learner};

fn main() {
    let dir = std::env::args().nth(1).expect("DIR");
    let test = friedman(2_000, 99, false);
    let write = |name: &str, x: &[Vec<f64>], y: &[f64]| {
        let mut s = String::from("x1,x2,x3,x4,x5,x6,x7,x8,x9,x10,y\n");
        for (r, v) in x.iter().zip(y) { s += &format!("{},{}\n", r.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","), v) }
        std::fs::write(format!("{}/{}.csv", dir, name), s).unwrap();
    };
    write("test", &test.x, &test.y);
    println!("rows  learner        seconds  rmse");
    for n in [1_000u32, 10_000, 100_000] {
        let train = friedman(n, 1, false);
        write(&format!("train-{}", n), &train.x, &train.y);
        for (name, l) in [("linear", Learner::Linear), ("boosted trees", Learner::BoostedTrees { rounds: 100, depth: 6, learning_rate: 0.3, classify: false })] {
            let start = Instant::now();
            let p = fit_predict(l, train.x.clone(), train.y.clone(), test.x.clone());
            let secs = start.elapsed().as_secs_f64();
            let rmse = (p.iter().zip(&test.y).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / test.y.len() as f64).sqrt();
            println!("{:>6} {:<14} {:>7.3} {:.3}", n, name, secs, rmse);
        }
    }
}

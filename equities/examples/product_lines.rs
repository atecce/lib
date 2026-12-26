//! Does a product line move its company's stock? FACTORS.md §7 on Apple: the
//! residual return around each earnings release (Apple's two-day return
//! less beta times SPY's, beta from the year before) against each product
//! line's revenue surprise that quarter (its year-over-year growth less its
//! average over the four quarters before: a naive expectation, no
//! consensus). Univariate for each line, then each line beside total
//! revenue: what a line explains that the total doesn't.
//!
//!     EQUITIES_PRICES=<closes> cargo run -p equities --example product_lines -- EARNINGS-DATES
//!
//! EARNINGS-DATES: a file of release days, "YYYY-MM-DD" a line (results
//! 8-Ks' filing days: perl/results_8ks.pl). Research, not a signal.

use chrono::NaiveDate;
use std::collections::BTreeMap;

fn ols(y: &[f64], xs: &[Vec<f64>]) -> Option<(Vec<f64>, Vec<f64>, f64)> {
    // y = b0 + Σ bk xk: coefficients, their t-statistics, R².
    let n = y.len();
    let k = xs.len() + 1;
    if n <= k + 2 { return None }
    let row = |i: usize| -> Vec<f64> { std::iter::once(1.0).chain(xs.iter().map(|x| x[i])).collect() };
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for i in 0..n {
        let r = row(i);
        for a in 0..k { xty[a] += r[a] * y[i]; for b in 0..k { xtx[a][b] += r[a] * r[b] } }
    }
    let inv = invert(xtx)?;
    let b: Vec<f64> = (0..k).map(|a| (0..k).map(|c| inv[a][c] * xty[c]).sum()).collect();
    let fitted: Vec<f64> = (0..n).map(|i| row(i).iter().zip(&b).map(|(x, b)| x * b).sum()).collect();
    let mean = y.iter().sum::<f64>() / n as f64;
    let sse: f64 = y.iter().zip(&fitted).map(|(y, f)| (y - f).powi(2)).sum();
    let sst: f64 = y.iter().map(|y| (y - mean).powi(2)).sum();
    let s2 = sse / (n - k) as f64;
    let t = (0..k).map(|a| b[a] / (s2 * inv[a][a]).sqrt()).collect();
    Some((b, t, 1.0 - sse / sst))
}

fn invert(mut m: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    let mut inv: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))?;
        if m[p][c].abs() < 1e-12 { return None }
        m.swap(c, p);
        inv.swap(c, p);
        let d = m[c][c];
        for j in 0..n { m[c][j] /= d; inv[c][j] /= d }
        for r in 0..n {
            if r == c { continue }
            let f = m[r][c];
            for j in 0..n { m[r][j] -= f * m[c][j]; inv[r][j] -= f * inv[c][j] }
        }
    }
    Some(inv)
}

fn main() {
    let path = std::env::args().nth(1).expect("EARNINGS-DATES");
    let releases: Vec<NaiveDate> = std::fs::read_to_string(path).unwrap().lines()
        .filter_map(|l| NaiveDate::parse_from_str(l.trim(), "%Y-%m-%d").ok()).collect();
    let aapl: BTreeMap<i32, f64> = equities::prices::closes("AAPL").into_iter().collect();
    let spy: BTreeMap<i32, f64> = equities::prices::closes("SPY").into_iter().collect();
    assert!(!aapl.is_empty() && !spy.is_empty(), "no compiled closes: set EQUITIES_PRICES");
    // Trading days both have, and each day's returns.
    let days: Vec<i32> = aapl.keys().copied().filter(|d| spy.contains_key(d)).collect();
    let ret = |m: &BTreeMap<i32, f64>, a: i32, b: i32| m[&b] / m[&a] - 1.0;

    // Each line's quarterly revenue, by quarter end.
    let lines: BTreeMap<String, Vec<(NaiveDate, f64)>> = equities::companies::aapl::breakdowns().into_iter()
        .filter_map(|(name, s)| name.strip_prefix("revenue:product=").map(|n| (n.to_string(), s))).collect();
    let total: Vec<(NaiveDate, f64)> = {
        let mut by: BTreeMap<NaiveDate, f64> = BTreeMap::new();
        for s in lines.values() { for &(d, v) in s { *by.entry(d).or_default() += v } }
        by.into_iter().collect()
    };
    // A series' surprise each quarter: ln growth on the year less the mean
    // of the four quarters' before.
    let surprises = |s: &[(NaiveDate, f64)]| -> BTreeMap<NaiveDate, f64> {
        let g: Vec<(NaiveDate, f64)> = (4..s.len()).filter(|&i| s[i].1 > 0.0 && s[i - 4].1 > 0.0)
            .map(|i| (s[i].0, (s[i].1 / s[i - 4].1).ln())).collect();
        (4..g.len()).map(|i| (g[i].0, g[i].1 - g[i - 4..i].iter().map(|x| x.1).sum::<f64>() / 4.0)).collect()
    };

    // The reaction to each quarter's release: the first release 10 to 60
    // days after its end; the two days from the close before it.
    let mut reaction: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for &(end, _) in &total {
        let Some(&r) = releases.iter().find(|r| (10..=60).contains(&(**r - end).num_days())) else { continue };
        let day = equities::prices::day(r);
        let Some(i) = days.iter().position(|&d| d >= day) else { continue };
        if i < 260 || i + 1 >= days.len() { continue }
        // Beta over the year ending a week before.
        let (a, s): (Vec<f64>, Vec<f64>) = (i - 255..i - 5).map(|k| (ret(&aapl, days[k - 1], days[k]), ret(&spy, days[k - 1], days[k]))).unzip();
        let (ma, ms) = (a.iter().sum::<f64>() / a.len() as f64, s.iter().sum::<f64>() / s.len() as f64);
        let beta = a.iter().zip(&s).map(|(a, s)| (a - ma) * (s - ms)).sum::<f64>() / s.iter().map(|s| (s - ms).powi(2)).sum::<f64>();
        let (from, to) = (days[i - 1], days[i + 1]);
        reaction.insert(end, ret(&aapl, from, to) - beta * ret(&spy, from, to));
    }

    let total_s = surprises(&total);
    println!("Apple: {} quarters with a reaction; residual two-day return's sd {:.1}%", reaction.len(),
             100.0 * { let v: Vec<f64> = reaction.values().copied().collect(); let m = v.iter().sum::<f64>() / v.len() as f64; (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt() });
    println!("\n{:<34} {:>3} {:>9} {:>6} {:>6}   beside total: {:>9} {:>6}", "line (surprise →  residual)", "n", "slope", "t", "R²", "slope", "t");
    let mut names: Vec<&String> = lines.keys().collect();
    names.sort();
    for name in names.into_iter().map(String::as_str).chain(["Total"]) {
        let s = if name == "Total" { total_s.clone() } else { surprises(&lines[name]) };
        let q: Vec<NaiveDate> = s.keys().copied().filter(|d| reaction.contains_key(d) && total_s.contains_key(d)).collect();
        let y: Vec<f64> = q.iter().map(|d| reaction[d]).collect();
        let x: Vec<f64> = q.iter().map(|d| s[d]).collect();
        let Some((b, t, r2)) = ols(&y, &[x.clone()]) else { continue };
        let beside = if name == "Total" { None } else { ols(&y, &[x, q.iter().map(|d| total_s[d]).collect()]) };
        print!("{:<34} {:>3} {:>9.3} {:>6.2} {:>6.2}", name, y.len(), b[1], t[1], r2);
        if let Some((b2, t2, _)) = beside { print!("   {:>22.3} {:>6.2}", b2[1], t2[1]) }
        println!();
    }
}

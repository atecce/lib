//! What moves together once the common factors are out: the principal
//! components of every compiled ticker's residual monthly return (its
//! excess return less its exposure to French's five factors and momentum,
//! fitted over the window), over the last 60 months. The returns choose the
//! groups, not a classification; names given afterwards only to read them.
//! For each component: its share of the residual variance, the tickers at
//! each end, how some named groups load on average, and its return
//! compounded, year by year (when a direction opened).
//!
//!     EQUITIES_PRICES=<closes> cargo run -p equities --example residual_pca -- FRENCH-CACHE
//!
//! Research, not a signal.

use chrono::{Datelike, NaiveDate};
use equities::sources::french;
use std::collections::BTreeMap;

const MONTHS: usize = 60;
const COMPONENTS: usize = 5;

fn residuals(y: &[f64], x: &[[f64; 6]]) -> Option<Vec<f64>> {
    // OLS of y on [1, x]; the residuals.
    let k = 7;
    let mut a = vec![vec![0.0; k]; k];
    let mut v = vec![0.0; k];
    for (row, &yi) in x.iter().zip(y) {
        let r: Vec<f64> = std::iter::once(1.0).chain(row.iter().copied()).collect();
        for i in 0..k { v[i] += r[i] * yi; for j in 0..k { a[i][j] += r[i] * r[j] } }
    }
    let b = solve(a, v)?;
    Some(x.iter().zip(y).map(|(row, yi)| yi - b[0] - row.iter().zip(&b[1..]).map(|(f, b)| f * b).sum::<f64>()).collect())
}

fn solve(mut a: Vec<Vec<f64>>, mut v: Vec<f64>) -> Option<Vec<f64>> {
    let n = v.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-12 { return None }
        a.swap(c, p); v.swap(c, p);
        for r in 0..n {
            if r == c { continue }
            let f = a[r][c] / a[c][c];
            for j in 0..n { a[r][j] -= f * a[c][j] }
            v[r] -= f * v[c];
        }
    }
    Some((0..n).map(|i| v[i] / a[i][i]).collect())
}

/// Eigenvalues and eigenvectors of a symmetric matrix (Jacobi), largest first.
fn eigen(mut m: Vec<Vec<f64>>) -> Vec<(f64, Vec<f64>)> {
    let n = m.len();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as i32 as f64).collect()).collect();
    for _ in 0..100 {
        let off: f64 = (0..n).flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j))).map(|(i, j)| m[i][j] * m[i][j]).sum();
        if off < 1e-18 { break }
        for p in 0..n {
            for q in p + 1..n {
                if m[p][q].abs() < 1e-15 { continue }
                let theta = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
                let t = theta.signum().max(0.0).mul_add(2.0, -1.0) / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let (c, s) = (1.0 / (t * t + 1.0).sqrt(), t / (t * t + 1.0).sqrt());
                for k in 0..n {
                    let (mkp, mkq) = (m[k][p], m[k][q]);
                    m[k][p] = c * mkp - s * mkq;
                    m[k][q] = s * mkp + c * mkq;
                }
                for k in 0..n {
                    let (mpk, mqk) = (m[p][k], m[q][k]);
                    m[p][k] = c * mpk - s * mqk;
                    m[q][k] = s * mpk + c * mqk;
                }
                for k in 0..n {
                    let (vkp, vkq) = (v[k][p], v[k][q]);
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut out: Vec<(f64, Vec<f64>)> = (0..n).map(|i| (m[i][i], (0..n).map(|k| v[k][i]).collect())).collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out
}

fn main() {
    let cache = std::env::args().nth(1).expect("FRENCH-CACHE");
    let read = |f: &str| std::fs::read_to_string(format!("{cache}/{f}")).expect(f);
    let factors = french::factors(&read("F-F_Research_Data_5_Factors_2x3.csv"), &read("F-F_Momentum_Factor.csv")).expect("factors");
    let months: Vec<NaiveDate> = factors.keys().rev().take(MONTHS).rev().copied().collect();
    let x: Vec<[f64; 6]> = months.iter().map(|m| { let f = factors[m]; [f.mkt_rf, f.smb, f.hml, f.rmw, f.cma, f.mom] }).collect();

    // Each ticker's residuals over the window, where it has every month.
    let mut names = Vec::new();
    let mut rows: Vec<Vec<f64>> = Vec::new();
    let mut raw: Vec<Vec<f64>> = Vec::new();
    for t in equities::prices::TICKERS {
        let mut end: BTreeMap<NaiveDate, f64> = BTreeMap::new();
        for (d, c) in equities::prices::closes(t) {
            let d = equities::prices::date(d);
            end.insert(NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap(), c);
        }
        let prev = |m: NaiveDate| end.range(..m).next_back().map(|(_, c)| *c);
        let r: Option<Vec<f64>> = months.iter().map(|m| Some(end.get(m)? / prev(*m)? - 1.0 - factors[m].rf)).collect();
        let Some(r) = r else { continue };
        let Some(e) = residuals(&r, &x) else { continue };
        names.push(t.to_string());
        raw.push(e.clone());
        // Standardized: co-movement, not the loudest stocks, makes the
        // components.
        let sd = (e.iter().map(|v| v * v).sum::<f64>() / MONTHS as f64).sqrt();
        rows.push(e.iter().map(|v| v / sd).collect());
    }
    let n = rows.len();
    // The dual: a 60 × 60 Gram matrix of the months, its eigenvectors the
    // components' returns; a ticker's loading, its residuals against them.
    let gram: Vec<Vec<f64>> = (0..MONTHS).map(|s| (0..MONTHS).map(|u| rows.iter().map(|r| r[s] * r[u]).sum::<f64>()).collect()).collect();
    let total: f64 = (0..MONTHS).map(|s| gram[s][s]).sum();
    let eig = eigen(gram);
    println!("{n} tickers with all {MONTHS} months ({} to {}); residual variance in the first {COMPONENTS} components: {:.0}%",
             months[0].format("%Y-%m"), months[MONTHS - 1].format("%Y-%m"), 100.0 * eig[..COMPONENTS].iter().map(|e| e.0).sum::<f64>() / total);
    let groups: [(&str, &[&str]); 4] = [
        ("semis", &["NVDA", "AMD", "AVGO", "MU", "INTC", "QCOM", "TXN", "ADI", "MCHP", "AMAT", "LRCX", "KLAC", "NXPI", "ON", "MPWR"]),
        ("cloud/infra", &["AMZN", "MSFT", "GOOGL", "ORCL", "NET", "CRWV", "IREN", "ANET", "DELL", "SMCI"]),
        ("software", &["CRM", "NOW", "ADBE", "WDAY", "INTU", "OKTA", "TWLO", "SNOW", "MDB", "ADSK", "PANW", "CRWD", "DDOG", "ZS", "HUBS"]),
        ("not tech", &["JPM", "XOM", "PG", "KO", "JNJ", "WMT", "CAT", "UNH"]),
    ];
    for (k, (value, f)) in eig.iter().take(COMPONENTS).enumerate() {
        // Loadings: each ticker's residuals against the component's months.
        let mut load: Vec<(f64, &str)> = rows.iter().zip(&names).map(|(r, t)| (r.iter().zip(f).map(|(a, b)| a * b).sum::<f64>() / value.sqrt(), t.as_str())).collect();
        load.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("\ncomponent {} ({:.1}% of residual variance)", k + 1, 100.0 * value / total);
        println!("  high: {}", load.iter().take(12).map(|l| l.1).collect::<Vec<_>>().join(" "));
        println!("  low:  {}", load.iter().rev().take(12).map(|l| l.1).collect::<Vec<_>>().join(" "));
        let at: BTreeMap<&str, f64> = load.iter().map(|l| (l.1, l.0)).collect();
        let means: Vec<String> = groups.iter().filter_map(|(g, ts)| {
            let v: Vec<f64> = ts.iter().filter_map(|t| at.get(t)).copied().collect();
            (!v.is_empty()).then(|| format!("{g} {:+.3} ({})", v.iter().sum::<f64>() / v.len() as f64, v.len()))
        }).collect();
        println!("  groups: {}", means.join(", "));
        // When it opened: the top 30 by loading less the bottom 30, equal
        // weights, their raw residual returns, summed by calendar year.
        let idx: BTreeMap<&str, usize> = names.iter().enumerate().map(|(i, t)| (t.as_str(), i)).collect();
        let top: Vec<usize> = load.iter().take(30).map(|l| idx[l.1]).collect();
        let bottom: Vec<usize> = load.iter().rev().take(30).map(|l| idx[l.1]).collect();
        let mut by_year: BTreeMap<i32, f64> = BTreeMap::new();
        for (s, m) in months.iter().enumerate() {
            let mean = |g: &[usize]| g.iter().map(|&i| raw[i][s]).sum::<f64>() / g.len() as f64;
            *by_year.entry(m.year()).or_default() += mean(&top) - mean(&bottom);
        }
        println!("  top 30 less bottom 30, residual, by year: {}", by_year.iter().map(|(y, r)| format!("{y} {:+.0}%", 100.0 * r)).collect::<Vec<_>>().join(", "));
    }
}

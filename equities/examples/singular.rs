//! The singular part of a company's return (FACTORS.md): what the common
//! factors don't explain. Each month, its excess return less its exposures
//! times the factors (the market, size, value, profitability, investment,
//! momentum: French's), the exposures fitted on the 60 months before only
//! (no look-ahead, and free to drift: conditional), compounded. What's left
//! is the company's own: no general model's. By era, and over the whole
//! sample for reference.
//!
//!     EQUITIES_PRICES=<closes> cargo run -p equities --example singular -- FRENCH-CACHE TICKER [ERA-START...]
//!
//! FRENCH-CACHE: the directory with French's 5-factor and momentum CSVs.
//! ERA-START: "YYYY-MM" days splitting the eras (2007-07 for the iPhone).
//! Writes "month,excess,expected,singular,cumulative" to stdout's end, for
//! charting. Research, not a signal.

use chrono::{Datelike, NaiveDate};
use equities::sources::french;
use std::collections::BTreeMap;

fn ols(y: &[f64], x: &[Vec<f64>]) -> Option<(Vec<f64>, Vec<f64>, f64)> {
    // y = b0 + Σ bk xk (x: one row of regressors an observation).
    let (n, k) = (y.len(), x.first()?.len() + 1);
    if n <= k + 2 { return None }
    let mut a = vec![vec![0.0; k]; k];
    let mut v = vec![0.0; k];
    for (row, &yi) in x.iter().zip(y) {
        let r: Vec<f64> = std::iter::once(1.0).chain(row.iter().copied()).collect();
        for i in 0..k { v[i] += r[i] * yi; for j in 0..k { a[i][j] += r[i] * r[j] } }
    }
    let inv = invert(a)?;
    let b: Vec<f64> = (0..k).map(|i| (0..k).map(|j| inv[i][j] * v[j]).sum()).collect();
    let fit = |row: &Vec<f64>| b[0] + row.iter().zip(&b[1..]).map(|(x, b)| x * b).sum::<f64>();
    let sse: f64 = x.iter().zip(y).map(|(r, yi)| (yi - fit(r)).powi(2)).sum();
    let m = y.iter().sum::<f64>() / n as f64;
    let sst: f64 = y.iter().map(|yi| (yi - m).powi(2)).sum();
    let s2 = sse / (n - k) as f64;
    Some((b.clone(), (0..k).map(|i| b[i] / (s2 * inv[i][i]).sqrt()).collect(), 1.0 - sse / sst))
}

fn invert(mut m: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    let mut inv: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as i32 as f64).collect()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))?;
        if m[p][c].abs() < 1e-12 { return None }
        m.swap(c, p); inv.swap(c, p);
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
    let mut args = std::env::args().skip(1);
    let cache = args.next().expect("FRENCH-CACHE");
    let ticker = args.next().expect("TICKER");
    let eras: Vec<NaiveDate> = args.filter_map(|a| NaiveDate::parse_from_str(&format!("{a}-01"), "%Y-%m-%d").ok()).collect();
    let read = |f: &str| std::fs::read_to_string(format!("{cache}/{f}")).expect(f);
    let factors = french::factors(&read("F-F_Research_Data_5_Factors_2x3.csv"), &read("F-F_Momentum_Factor.csv")).expect("French's factors");

    // Month-end closes (adjusted) → monthly returns, by the month's first day.
    let closes = equities::prices::closes(&ticker);
    assert!(!closes.is_empty(), "no compiled closes for {ticker}: set EQUITIES_PRICES");
    let mut month_end: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for (day, c) in closes {
        let d = equities::prices::date(day);
        month_end.insert(NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap(), c);
    }
    let months: Vec<(NaiveDate, f64)> = month_end.iter().zip(month_end.iter().skip(1))
        .map(|((_, a), (m, b))| (*m, b / a - 1.0)).collect();
    // The months with factors, as (month, excess return, regressors).
    let rows: Vec<(NaiveDate, f64, Vec<f64>)> = months.iter().filter_map(|&(m, r)| {
        let f = factors.get(&m)?;
        Some((m, r - f.rf, vec![f.mkt_rf, f.smb, f.hml, f.rmw, f.cma, f.mom]))
    }).collect();
    let names = ["market", "size", "value", "profitability", "investment", "momentum"];

    // Over the whole sample, for reference.
    let (b, t, r2) = ols(&rows.iter().map(|r| r.1).collect::<Vec<_>>(), &rows.iter().map(|r| r.2.clone()).collect::<Vec<_>>()).expect("a fit");
    println!("{ticker}: {} months, {} to {}", rows.len(), rows[0].0.format("%Y-%m"), rows.last().unwrap().0.format("%Y-%m"));
    println!("whole sample: alpha {:+.2}% a month (t {:.2}), R² {:.2}", 100.0 * b[0], t[0], r2);
    for (i, n) in names.iter().enumerate() { println!("  {n:<14} {:+.2} (t {:.2})", b[i + 1], t[i + 1]) }

    // Conditional: exposures from the 60 months before each.
    const WINDOW: usize = 60;
    let mut singular: Vec<(NaiveDate, f64, f64, f64)> = Vec::new(); // month, excess, expected, singular
    for i in WINDOW..rows.len() {
        let w = &rows[i - WINDOW..i];
        let Some((b, _, _)) = ols(&w.iter().map(|r| r.1).collect::<Vec<_>>(), &w.iter().map(|r| r.2.clone()).collect::<Vec<_>>()) else { continue };
        // Expected: the exposures times the factors, no alpha (an alpha is
        // what we're measuring).
        let expected: f64 = rows[i].2.iter().zip(&b[1..]).map(|(f, b)| f * b).sum();
        singular.push((rows[i].0, rows[i].1, expected, rows[i].1 - expected));
    }

    // By era: the singular return's compounded total and yearly rate, its
    // monthly mean's t, against the company's own total.
    let mut bounds = vec![singular[0].0];
    bounds.extend(eras.iter().copied().filter(|e| *e > singular[0].0));
    bounds.push(NaiveDate::from_ymd_opt(9999, 1, 1).unwrap());
    println!("\nthe singular part (exposures from the 60 months before):");
    println!("  {:<17} {:>6} {:>14} {:>12} {:>6} {:>14}", "era", "months", "singular, all", "a year", "t", "total, all");
    for w in bounds.windows(2) {
        let s: Vec<&(NaiveDate, f64, f64, f64)> = singular.iter().filter(|r| r.0 >= w[0] && r.0 < w[1]).collect();
        if s.len() < 6 { continue }
        let n = s.len() as f64;
        let comp = |f: &dyn Fn(&(NaiveDate, f64, f64, f64)) -> f64| s.iter().map(|r| (1.0 + f(r)).ln()).sum::<f64>();
        let (ls, lt) = (comp(&|r| r.3), comp(&|r| r.1));
        let mean = s.iter().map(|r| r.3).sum::<f64>() / n;
        let sd = (s.iter().map(|r| (r.3 - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
        println!("  {} to {}  {:>6} {:>13.0}% {:>11.1}% {:>6.2} {:>13.0}%", s[0].0.format("%Y-%m"), s.last().unwrap().0.format("%Y-%m"),
                 s.len(), 100.0 * (ls.exp() - 1.0), 100.0 * ((ls * 12.0 / n).exp() - 1.0), mean / (sd / n.sqrt()), 100.0 * (lt.exp() - 1.0));
    }
    println!("\nmonth,excess,expected,singular,cumulative");
    let mut cum = 0.0;
    for (m, e, x, s) in &singular {
        cum += (1.0 + s).ln();
        println!("{},{:.5},{:.5},{:.5},{:.4}", m.format("%Y-%m"), e, x, s, cum.exp());
    }
}

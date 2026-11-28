//! Rates of return: the money-weighted annual rate of dated cash flows
//! (XIRR), and a rate's premium over another in points a year: what the
//! portfolio's "over r" says per year (CAPITAL.md, "Rates of return").

use chrono::NaiveDate;

/// XIRR: the annual rate r at which dated cash flows are worth nothing net,
///
///   Σ c_i / (1 + r)^(t_i) = 0,   t_i = (day_i − first day) / 365,
///
/// money in negative, money out (or held, at its value) positive. The
/// money-weighted return of flows at irregular dates (CAPITAL.md, "Rates of
/// return"). Newton's method from 10%, kept inside a bracket where the sum
/// changes sign and bisecting when a step would leave it. None when the
/// flows don't change sign, or no rate in (−99.99%, +1000%) solves them.
pub fn xirr(flows: &[(NaiveDate, f64)]) -> Option<f64> {
    let first = flows.iter().map(|f| f.0).min()?;
    let years: Vec<(f64, f64)> = flows.iter().map(|&(d, c)| ((d - first).num_days() as f64 / 365.0, c)).collect();
    let npv = |r: f64| years.iter().map(|&(t, c)| c / (1.0 + r).powf(t)).sum::<f64>();
    let slope = |r: f64| years.iter().map(|&(t, c)| -t * c / (1.0 + r).powf(t + 1.0)).sum::<f64>();
    let scale: f64 = years.iter().map(|(_, c)| c.abs()).sum();
    let (mut lo, mut hi) = (-0.9999, 10.0);
    let (f_lo, f_hi) = (npv(lo), npv(hi));
    if !(f_lo.is_finite() && f_hi.is_finite()) || f_lo.signum() == f_hi.signum() { return None }
    let mut r = 0.1_f64.clamp(lo, hi);
    for _ in 0..200 {
        let f = npv(r);
        if f.abs() <= 1e-10 * scale { return Some(r) }
        if f.signum() == f_lo.signum() { lo = r } else { hi = r }
        let next = r - f / slope(r);
        r = if next.is_finite() && next > lo && next < hi { next } else { (lo + hi) / 2.0 };
        if hi - lo < 1e-12 { return Some(r) }
    }
    Some(r)
}

/// A rate's premium over a base, in percentage points a year, signed and to
/// a tenth: "+3.3 pts/yr", "-2.5 pts/yr". Rates are fractions (0.075).
/// Exported to the apps (uniffi): the same code the server runs.
#[uniffi::export]
pub fn premium_per_year(rate: f64, base: f64) -> String {
    let points = (rate - base) * 100.0;
    // Round half away from zero to a tenth, and never show "-0.0".
    let tenths = (points * 10.0).round() / 10.0;
    let tenths = if tenths == 0.0 { 0.0 } else { tenths };
    format!("{}{:.1} pts/yr", if tenths >= 0.0 { "+" } else { "" }, tenths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xirr_solves_known_rates() {
        let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).unwrap();
        let close = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-6);
        // $100 in, $110 out a year (365 days) later: 10%.
        assert!(close(xirr(&[(d(2025, 1, 1), -100.0), (d(2026, 1, 1), 110.0)]), 0.10));
        // $100 in twice, a year apart, $231 out a year after the second:
        // 100 x 1.1^2 + 100 x 1.1 = 231, so 10%.
        assert!(close(xirr(&[(d(2023, 1, 1), -100.0), (d(2024, 1, 1), -100.0), (d(2024, 12, 31), 231.0)]), 0.10));
        // A loss: $100 in, $80 out a year later: -20%.
        assert!(close(xirr(&[(d(2025, 1, 1), -100.0), (d(2026, 1, 1), 80.0)]), -0.20));
        // No sign change: no rate.
        assert_eq!(xirr(&[(d(2025, 1, 1), -100.0), (d(2026, 1, 1), -10.0)]), None);
        assert_eq!(xirr(&[]), None);
    }

    #[test]
    fn premium_in_points_a_year() {
        assert_eq!(premium_per_year(0.075, 0.042), "+3.3 pts/yr");
        assert_eq!(premium_per_year(0.02, 0.045), "-2.5 pts/yr");
        assert_eq!(premium_per_year(0.04, 0.04), "+0.0 pts/yr");
    }
}

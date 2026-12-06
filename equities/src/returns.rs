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

/// Rates for less than a year aren't annualized (the GIPS standard): a
/// week's move, compounded over a year, is noise made enormous.
pub const ANNUALIZE_AFTER_DAYS: i32 = 365;

/// Dollars on a day: days since 1970-01-01, as the protos count them.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Flow {
    pub epoch_day: i32,
    pub amount: f64,
}

/// A position as its rates are solved from: the buys behind the shares
/// still held (`lots`, dollars paid, positive) and the dividends received
/// since the oldest (`dividends`, cash in, positive); what the brokerage
/// says the position cost (`cost`, which holds every dollar it took, so the
/// lots are scaled to it) and what the lots add up to (`lots_cost`); what
/// it's worth now (`value`); and what the lots' dollars would be worth in
/// the baseline, the market, and at the 10-year yield of each buy day (r10).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Held {
    pub lots: Vec<Flow>,
    pub dividends: Vec<Flow>,
    pub cost: f64,
    pub lots_cost: f64,
    pub value: f64,
    pub baseline_value: f64,
    pub market_value: Option<f64>,
    pub r10_value: Option<f64>,
}

/// Annual rates (XIRR): yours, dividends in, and the same dollars on the
/// same days in the baseline, the market, and at r10. None where not
/// solvable.
#[derive(Clone, Copy, Debug, Default, PartialEq, uniffi::Record)]
pub struct Rates {
    pub own: Option<f64>,
    pub baseline: Option<f64>,
    pub market: Option<f64>,
    pub r10: Option<f64>,
}

fn epoch_date(day: i32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(1970, 1, 1)?.checked_add_signed(chrono::Duration::days(day as i64))
}

/// The rates of positions pooled: one position's, an account's, the whole
/// portfolio's. Positions whose oldest held buy is under a year old on
/// `today` (days since 1970) are left out, as are those without lots. Each
/// side's flows are the buys (scaled to the brokerage's cost), money in,
/// and the end worth (scaled likewise; yours as the brokerage values it),
/// money out; your side adds the dividends.
/// Exported to the apps (uniffi): the same code the server runs.
#[uniffi::export]
pub fn rates(positions: &[Held], today: i32) -> Rates {
    let (mut own, mut base, mut market, mut r10) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let Some(end) = epoch_date(today) else { return Rates::default() };
    for p in positions {
        let Some(since) = p.lots.iter().map(|l| l.epoch_day).min() else { continue };
        if today - since < ANNUALIZE_AFTER_DAYS || p.lots_cost <= 0.0 { continue }
        let k = p.cost / p.lots_cost;
        let dated = |flows: &[Flow], scale: f64| flows.iter().filter(|f| f.epoch_day >= since)
            .map(|f| Some((epoch_date(f.epoch_day)?, f.amount * scale))).collect::<Option<Vec<_>>>();
        let (Some(buys), Some(divs)) = (dated(&p.lots, -k), dated(&p.dividends, 1.0)) else { continue };
        own.extend([buys.clone(), divs, vec![(end, p.value)]].concat());
        base.extend([buys.clone(), vec![(end, p.baseline_value * k)]].concat());
        if let Some(v) = p.market_value { market.extend([buys.clone(), vec![(end, v * k)]].concat()) }
        if let Some(v) = p.r10_value { r10.extend([buys, vec![(end, v * k)]].concat()) }
    }
    let solve = |f: &[(NaiveDate, f64)]| if f.is_empty() { None } else { xirr(f) };
    Rates { own: solve(&own), baseline: solve(&base), market: solve(&market), r10: solve(&r10) }
}

/// What dollars bought on each lot's day (`lots`: day, dollars) would be
/// worth on `today` compounding at the 10-year yield of that day (`yields`:
/// day, percent; FRED's DGS10), each lot ℓ on day d at y percent being
/// ℓ (1 + y/100)^((today − d)/365): r10, the rate a ten-year note bought
/// then and held to maturity would have paid, with no price risk
/// (CAPITAL.md, "The premium on r"). None without a yield within ten days
/// before a lot. `yields` oldest first. Exported to the apps: computed
/// where it's shown, not sent.
#[uniffi::export]
pub fn r10_value(lots: &[Flow], yields: &[Flow], today: i32) -> Option<f64> {
    lots.iter().map(|lot| {
        let i = yields.partition_point(|y| y.epoch_day <= lot.epoch_day);
        let y = yields.get(i.checked_sub(1)?)?;
        (lot.epoch_day - y.epoch_day <= 10)
            .then(|| lot.amount * (1.0 + y.amount / 100.0).powf((today - lot.epoch_day) as f64 / 365.0))
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r10_compounds_each_lot_at_its_days_yield() {
        let day = epoch;
        let ten = [Flow { epoch_day: day(2024, 1, 2), amount: 4.0 }, Flow { epoch_day: day(2025, 1, 2), amount: 5.0 }];
        let lot = |d: i32| Flow { epoch_day: d, amount: 100.0 };
        // $100 at 4% for a year (365 days), $100 at 5% for minus a day.
        let v = r10_value(&[lot(day(2024, 1, 2)), lot(day(2025, 1, 2))], &ten, day(2025, 1, 1)).unwrap();
        assert!((v - (104.0 + 100.0 * 1.05f64.powf(-1.0 / 365.0))).abs() < 1e-9);
        // No yield near the day: none.
        assert_eq!(r10_value(&[lot(day(2023, 1, 2))], &ten, day(2025, 1, 1)), None);
    }

    fn epoch(y: i32, m: u32, d: u32) -> i32 {
        (NaiveDate::from_ymd_opt(y, m, d).unwrap() - NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()).num_days() as i32
    }

    #[test]
    fn rates_of_held_positions() {
        // $100 in two years ago (scaled by the brokerage's cost to $200),
        // worth $242 now: 10% a year; the baseline's $110.25 (x2), 5%.
        let today = epoch(2026, 1, 1);
        let held = Held {
            lots: vec![Flow { epoch_day: epoch(2024, 1, 1), amount: 100.0 }], dividends: vec![],
            cost: 200.0, lots_cost: 100.0, value: 242.0, baseline_value: 110.25, market_value: None, r10_value: Some(100.0),
        };
        let r = rates(&[held.clone()], today);
        assert!((r.own.unwrap() - 0.10).abs() < 2e-3, "{:?}", r);
        assert!((r.baseline.unwrap() - 0.05).abs() < 2e-3, "{:?}", r);
        assert_eq!(r.market, None);
        assert!(r.r10.unwrap().abs() < 1e-9);
        // Under a year old: not annualized, and adds nothing pooled.
        let young = Held { lots: vec![Flow { epoch_day: epoch(2025, 6, 1), amount: 100.0 }], ..held.clone() };
        assert_eq!(rates(&[young.clone()], today), Rates::default());
        assert_eq!(rates(&[held, young], today), r);
    }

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

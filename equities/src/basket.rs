//! A basket of long and short positions measured: the covariance of its
//! names' daily returns (Σ, from their closes, annualized), the positions'
//! vector of dollars (w, a short negative), and from them the basket's
//! risk (√(wᵀΣw)), its exposure to the market (wᵀβ: each name's beta to
//! it, in dollars), and each position's share of the risk
//! (wᵢ(Σw)ᵢ / wᵀΣw). For the owner's own positions and decisions; a
//! description of how they've moved together, not advice.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;

/// A day's close.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DayClose {
    pub day: NaiveDate,
    pub close: f64,
}

/// A name's closes.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct NameCloses {
    pub ticker: String,
    pub closes: Vec<DayClose>,
}

/// A position: dollars long, or short (negative).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Leg {
    pub ticker: String,
    pub dollars: f64,
}

/// A position measured.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LegRisk {
    pub ticker: String,
    pub dollars: f64,
    /// Its own volatility, annualized (0.40: 40%).
    pub volatility: f64,
    /// Its beta to the market.
    pub beta: f64,
    /// Its share of the basket's variance (the shares sum to 1; a hedge's
    /// is negative).
    pub share_of_risk: f64,
}

/// The basket measured.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BasketRisk {
    pub legs: Vec<LegRisk>,
    /// A year's standard deviation of the basket's dollar change.
    pub volatility_dollars: f64,
    /// Its dollar exposure to the market: what a 1% rise in the market adds,
    /// ×100 (wᵀβ).
    pub beta_dollars: f64,
    /// The names' correlations, in the legs' order.
    pub correlations: Vec<Vec<f64>>,
    /// The days the returns are over (common to every name and the market).
    pub days: u32,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

/// Trading days a year, to annualize.
const YEAR: f64 = 252.0;

/// The basket of `legs` over the last `window` days its names and
/// `market` all have a close for.
#[uniffi::export]
pub fn basket_risk(names: Vec<NameCloses>, market: Vec<DayClose>, legs: Vec<Leg>, window: u32) -> BasketRisk {
    let by_name: BTreeMap<&str, BTreeMap<NaiveDate, f64>> =
        names.iter().map(|n| (n.ticker.as_str(), n.closes.iter().map(|c| (c.day, c.close)).collect())).collect();
    let market: BTreeMap<NaiveDate, f64> = market.iter().map(|c| (c.day, c.close)).collect();
    // The days every leg and the market have.
    let mut days: BTreeSet<NaiveDate> = market.keys().copied().collect();
    for l in &legs {
        let have: BTreeSet<NaiveDate> = by_name.get(l.ticker.as_str()).map(|m| m.keys().copied().collect()).unwrap_or_default();
        days = days.intersection(&have).copied().collect();
    }
    let days: Vec<NaiveDate> = days.into_iter().collect();
    let keep = days.len().saturating_sub(window as usize + 1);
    let days = &days[keep..];
    let returns = |closes: &BTreeMap<NaiveDate, f64>| -> Vec<f64> {
        days.windows(2).map(|w| closes[&w[1]] / closes[&w[0]] - 1.0).collect()
    };
    let n = days.len().saturating_sub(1);
    let empty = BasketRisk { legs: Vec::new(), volatility_dollars: 0.0, beta_dollars: 0.0, correlations: Vec::new(), days: 0, from: None, to: None };
    if n < 20 || legs.is_empty() { return empty }
    let r: Vec<Vec<f64>> = legs.iter().map(|l| returns(&by_name[l.ticker.as_str()])).collect();
    let m = returns(&market);
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
    let cov = |x: &[f64], y: &[f64]| {
        let (mx, my) = (mean(x), mean(y));
        x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>() / (x.len() as f64 - 1.0)
    };
    let k = legs.len();
    let sigma: Vec<Vec<f64>> = (0..k).map(|i| (0..k).map(|j| cov(&r[i], &r[j]) * YEAR).collect()).collect();
    let var_m = cov(&m, &m);
    let beta: Vec<f64> = (0..k).map(|i| cov(&r[i], &m) / var_m).collect();
    let w: Vec<f64> = legs.iter().map(|l| l.dollars).collect();
    let sw: Vec<f64> = (0..k).map(|i| (0..k).map(|j| sigma[i][j] * w[j]).sum()).collect();
    let variance: f64 = (0..k).map(|i| w[i] * sw[i]).sum();
    BasketRisk {
        legs: (0..k).map(|i| LegRisk {
            ticker: legs[i].ticker.clone(), dollars: w[i], volatility: sigma[i][i].sqrt(), beta: beta[i],
            share_of_risk: if variance > 0.0 { w[i] * sw[i] / variance } else { 0.0 },
        }).collect(),
        volatility_dollars: variance.max(0.0).sqrt(),
        beta_dollars: (0..k).map(|i| w[i] * beta[i]).sum(),
        correlations: (0..k).map(|i| (0..k).map(|j| sigma[i][j] / (sigma[i][i] * sigma[j][j]).sqrt()).collect()).collect(),
        days: n as u32,
        from: days.first().copied(),
        to: days.last().copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn closes(start: f64, moves: &[f64]) -> Vec<DayClose> {
        let mut c = start;
        let d0 = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let mut out = vec![DayClose { day: d0, close: c }];
        for (i, m) in moves.iter().enumerate() {
            c *= 1.0 + m;
            out.push(DayClose { day: d0 + chrono::Days::new(i as u64 + 1), close: c });
        }
        out
    }

    /// Invented: A moves twice the market, B moves with it; long $2 of A
    /// and short $4 of B is market neutral, and B's leg is the hedge.
    #[test]
    fn a_neutral_long_short() {
        let mkt: Vec<f64> = (0..60).map(|i| if i % 2 == 0 { 0.01 } else { -0.008 }).collect();
        let a: Vec<f64> = mkt.iter().map(|m| 2.0 * m).collect();
        let names = vec![NameCloses { ticker: "A".into(), closes: closes(100.0, &a) },
                         NameCloses { ticker: "B".into(), closes: closes(50.0, &mkt) }];
        let r = basket_risk(names, closes(400.0, &mkt), vec![Leg { ticker: "A".into(), dollars: 2.0 }, Leg { ticker: "B".into(), dollars: -4.0 }], 252);
        assert_eq!(r.days, 60);
        assert!((r.legs[0].beta - 2.0).abs() < 1e-9 && (r.legs[1].beta - 1.0).abs() < 1e-9);
        assert!(r.beta_dollars.abs() < 1e-9, "neutral: {}", r.beta_dollars);
        assert!(r.volatility_dollars < 1e-9, "perfectly hedged: {}", r.volatility_dollars);
        assert!((r.correlations[0][1] - 1.0).abs() < 1e-9);
    }
}

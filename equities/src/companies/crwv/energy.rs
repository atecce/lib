//! CoreWeave's power, as crate::energy reads a company: the capacity it
//! has active (energized, serving customers) and contracted (secured, to
//! be delivered), as its results releases and 10-Ks state them. "More than"
//! and "approximately" figures are taken as stated. It reports no energy
//! drawn, so these are capacity alone.

use crate::energy::{Basis, Reading};
use chrono::NaiveDate;

/// (day, active MW, contracted MW, source).
const STATED: &[(i32, u32, u32, Option<f64>, Option<f64>, &str)] = &[
    (2023, 12, 31, Some(70.0), None, "10-K for 2025: 10 data centers, approximately 70 MW active"),
    (2024, 12, 31, Some(360.0), None, "10-K for 2025: 32 data centers, approximately 360 MW active"),
    // These two found by sources::releases (perl/releases_rs.pl).
    (2025, 3, 31, Some(420.0), Some(1_600.0), "Q1 2025 results release: approximately 420 MW active, 1.6 GW contracted at quarter end"),
    (2025, 6, 30, Some(470.0), Some(2_200.0), "Q2 2025 results release: approximately 470 MW active, contracted up 600 MW to 2.2 GW"),
    (2025, 9, 30, Some(590.0), Some(2_900.0), "Q3 2025 results release"),
    (2025, 12, 31, Some(850.0), Some(3_100.0), "Q4 2025 results release; 10-K for 2025 (43 data centers)"),
    (2026, 3, 31, Some(1_000.0), Some(3_500.0), "Q1 2026 results release"),
    (2026, 6, 30, Some(1_500.0), Some(3_700.0), "Q2 2026 results release"),
    (2026, 9, 30, Some(1_700.0), Some(4_600.0), "Q3 2026 results release"),
];

/// Each day stated: active capacity ("data centers, active") and contracted
/// ("contracted"), as of that day.
pub fn readings() -> Vec<Reading> {
    let mut out = Vec::new();
    for &(y, m, d, active, contracted, _) in STATED {
        let day = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        for (scope, mw) in [("data centers, active", active), ("contracted", contracted)] {
            if let Some(mw) = mw {
                out.push(Reading { from: day, to: day, scope, drawn_mw: None, drawn_mwh: None, drawn: Basis::Reported,
                                   capacity_mw: Some(mw), cost_usd: None, cents_per_kwh: None });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    /// Active capacity grows, and stays under contracted.
    #[test]
    fn active_grows_under_contracted() {
        let r = super::readings();
        let active: Vec<f64> = r.iter().filter(|x| x.scope.ends_with("active")).filter_map(|x| x.capacity_mw).collect();
        assert!(active.windows(2).all(|w| w[0] < w[1]));
        for x in r.iter().filter(|x| x.scope == "contracted") {
            let a = r.iter().find(|y| y.to == x.to && y.scope.ends_with("active")).unwrap();
            assert!(a.capacity_mw < x.capacity_mw);
        }
    }
}

//! Tesla's long-lived assets by where they are (its segment note's
//! geography table), each balance sheet day, as filed: the United States
//! and the rest as one ("International") to 2021, Germany and China named
//! from 2022 to 2025, "Other international" since; read by
//! long_lived_assets.spec into filed_long_lived_assets.rs.

use chrono::NaiveDate;

/// Long-lived assets at a day by region, as filed (dollars): us-gaap's
/// NoncurrentAssets on the StatementGeographicalAxis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongLivedAssetsByRegion {
    pub date: NaiveDate,
    pub united_states: f64,
    /// Everywhere else as one, to 2021.
    pub international: Option<f64>,
    pub germany: Option<f64>,
    pub china: Option<f64>,
    pub other_international: Option<f64>,
    pub total: f64,
}

impl LongLivedAssetsByRegion {
    /// Outside the United States.
    pub fn abroad(&self) -> f64 { self.total - self.united_states }
    /// The regions' sum, as the lines add to it.
    pub fn summed(&self) -> f64 {
        self.united_states + self.international.unwrap_or(0.0) + self.germany.unwrap_or(0.0) + self.china.unwrap_or(0.0) + self.other_international.unwrap_or(0.0)
    }
}

/// Each balance sheet day's, oldest first.
pub use super::filed_long_lived_assets::long_lived_assets;

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines add to the total every day; Gigafactory Berlin and
    /// Shanghai as filed at the end of 2022 ($3,547 and $2,978 million);
    /// the end of 2012's $562 million, nearly all American.
    #[test]
    fn by_region_as_filed() {
        let all = long_lived_assets();
        assert!(all.len() >= 40, "{}", all.len());
        for a in all { assert!((a.summed() - a.total).abs() < 1.5e6, "{}", a.date) }
        let at = |y, m, d| all.iter().find(|a| a.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        let e22 = at(2022, 12, 31);
        assert_eq!((e22.germany, e22.china, e22.total), (Some(3_547e6), Some(2_978e6), 29_037e6));
        let e12 = at(2012, 12, 31);
        assert_eq!((e12.united_states, e12.international, e12.total), (552_302e3, Some(9_998e3), 562_300e3));
    }
}

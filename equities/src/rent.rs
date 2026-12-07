//! Rents by place: what landlords report charging, market by market, read
//! from their filings (an apartment REIT's quarterly release: each metro's
//! units and average monthly rent). Location, location, location: one
//! metro's rent, from many companies and sources, is the measure; this
//! module reads each company's table, and the caller keys them by market.

use regex::Regex;
use std::sync::LazyLock;

/// A measure for one market, from a company's table by market.
#[derive(Clone, Debug, PartialEq)]
pub struct MarketMetric {
    pub market: String,
    /// "units", "average_rent" (dollars a month).
    pub name: &'static str,
    pub value: f64,
}

/// An apartment REIT's portfolio by market (Equity Residential's
/// "Markets/Metro Areas Properties Units NOI Rate" table): each market's
/// apartment units and average monthly rental rate. Subtotals and the total
/// are left out.
pub fn by_market(text: &str) -> Vec<MarketMetric> {
    static TABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Markets/Metro Areas Properties Units NOI Rate (.{0,2000}?) Total ").unwrap());
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z][A-Za-z.,'/ ]*?) (\d{1,3}) (\d{1,3}(?:,\d{3})*) \d{1,3}\.\d % \$? ?(\d{1,2},\d{3}|\d{3,4})").unwrap());
    let Some(t) = TABLE.captures(text) else { return Vec::new() };
    let mut out = Vec::new();
    let table = &t[1];
    for r in ROW.captures_iter(table) {
        let start = r.get(1).unwrap().start();
        // A subtotal ("Subtotal – Southern California") is the markets above it.
        let before = &table[table.floor_char_boundary(start.saturating_sub(14))..start];
        let market = r[1].trim().to_string();
        if market.is_empty() || market.contains("Subtotal") || before.contains("Subtotal") { continue }
        let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
        if let (Some(units), Some(rent)) = (num(&r[3]), num(&r[4])) {
            out.push(MarketMetric { market: market.clone(), name: "units", value: units });
            out.push(MarketMetric { market, name: "average_rent", value: rent });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equity_residentials_markets() {
        let text = "2nd Quarter 2026 Earnings Release Markets/Metro Areas Properties Units NOI Rate Los Angeles 55 14,035 15.5 % $ 3,021 Orange County 12 3,718 4.8 % 3,056 \
                    Subtotal – Southern California 77 19,978 23.4 % 3,063 New York 34 8,685 14.3 % 4,942 Dallas/Austin 16 4,972 2.6 % 1,902 Total 312 85,520 100.0 % $ 3,138 Properties";
        let m = by_market(text);
        let rent = |market: &str| m.iter().find(|x| x.market == market && x.name == "average_rent").map(|x| x.value);
        assert_eq!(rent("Los Angeles"), Some(3_021.0));
        assert_eq!(rent("New York"), Some(4_942.0));
        assert_eq!(rent("Dallas/Austin"), Some(1_902.0));
        assert_eq!(rent("Southern California"), None);
        assert_eq!(m.len(), 8);
    }
}

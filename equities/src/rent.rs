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

/// A table by market laid out as "market, homes, this period's $, the prior
/// period's $": the rows after `header`, up to the total. Markets grouped by
/// region (AvalonBay's) name the region before its first market ("Mid-
/// Atlantic Washington DC") and repeat it as a subtotal row ("Mid-Atlantic
/// 12,655 …"): a name another row's begins with is a region, its own row
/// left out and its name taken off its markets'. `metric` names the dollars.
pub fn by_market_table(text: &str, header: &str, metric: &'static str) -> Vec<MarketMetric> {
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"([A-Z][A-Za-z.,&;/' -]*?) (\d{1,3},\d{3}|\d{2,3}) \$? ?(\d{1,2},\d{3}|\d{3,4}) \$? ?(?:\d{1,2},\d{3}|\d{3,4}) \(?[\d.]+\)? %"
    ).unwrap());
    let Some(start) = text.find(header) else { return Vec::new() };
    let rest = &text[start + header.len()..];
    // The rows begin after the column headings, which end in "% Change".
    let head = &rest[..rest.floor_char_boundary(rest.len().min(400))];
    let rest = &rest[head.rfind("% Change").map_or(0, |i| i + "% Change".len())..];
    let end = rest.find(" Total ").map_or(rest.len().min(6000), |e| e.min(6000));
    let section = &rest[..rest.floor_char_boundary(end)];
    let rows: Vec<(String, f64, f64)> = ROW.captures_iter(section).filter_map(|r| {
        let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
        let name = r[1].trim().replace("&#47;", "/").trim_start_matches(|c: char| !c.is_alphabetic()).to_string();
        Some((name, num(&r[2])?, num(&r[3])?))
    }).collect();
    let regions: Vec<String> = rows.iter().map(|r| r.0.clone())
        .filter(|n| rows.iter().any(|o| o.0.len() > n.len() && o.0.starts_with(&format!("{} ", n))))
        .collect();
    let mut out = Vec::new();
    for (name, homes, dollars) in rows {
        if regions.contains(&name) { continue }
        let market = regions.iter().filter(|r| name.starts_with(&format!("{} ", r))).max_by_key(|r| r.len())
            .map_or(name.clone(), |r| name[r.len() + 1..].to_string());
        out.push(MarketMetric { market: market.clone(), name: "units", value: homes });
        out.push(MarketMetric { market, name: metric, value: dollars });
    }
    out
}

#[cfg(test)]
mod table_tests {
    use super::*;

    #[test]
    fn avalonbays_regions_and_markets() {
        let text = "Average Monthly Revenue Per Occupied Home Economic Occupancy Residential Revenue ($000s)(1) Q2 26 Q2 25 % Change \
            Boston, MA 9,697 $ 3,470 $ 3,421 1.4 % 96.0 % 96.5 % (0.5) % $ 96,930 $ 96,061 0.9 % \
            Metro NY&#47;NJ New York City 3,608 4,571 4,421 3.4 % 96.4 % 96.4 % — % 47,696 46,144 3.4 % \
            New Jersey 5,378 3,448 3,439 0.3 % 96.3 % 96.3 % — % 53,592 53,446 0.3 % \
            Metro NY&#47;NJ 12,795 3,883 3,813 1.8 % 96.4 % 96.3 % 0.1 % 143,637 140,953 1.9 % Total 80,000";
        let m = by_market_table(text, "Average Monthly Revenue Per Occupied Home", "revenue_per_occupied_home");
        let get = |market: &str| m.iter().find(|x| x.market == market && x.name == "revenue_per_occupied_home").map(|x| x.value);
        assert_eq!(get("Boston, MA"), Some(3_470.0));
        assert_eq!(get("New York City"), Some(4_571.0));
        assert_eq!(get("New Jersey"), Some(3_448.0));
        assert_eq!(get("Metro NY/NJ"), None);
    }
}

/// Every table by market this module reads, tried on one document:
/// Equity Residential's portfolio table, and the "City, ST, homes, $, $"
/// layout under each header known (AvalonBay's revenue per occupied home).
pub fn read(text: &str) -> Vec<MarketMetric> {
    let mut out = by_market(text);
    if out.is_empty() {
        out = by_market_table(text, "Average Monthly Revenue Per Occupied Home", "revenue_per_occupied_home");
    }
    out
}

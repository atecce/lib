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
/// layout under each header known (AvalonBay's revenue per occupied home),
/// and Mid-America's four groups (its average effective rent).
pub fn read(text: &str) -> Vec<MarketMetric> {
    let mut out = by_market(text);
    if out.is_empty() {
        out = by_market_table(text, "Average Monthly Revenue Per Occupied Home", "revenue_per_occupied_home");
    }
    if out.is_empty() {
        out = by_market_groups(text, "Average Effective Rent per Unit Units", 4, 3, "average_effective_rent");
    }
    if out.is_empty() {
        out = camden(text);
    }
    if out.is_empty() {
        out = single_family(text);
    }
    if out.is_empty() {
        out = amh(text);
    }
    if out.is_empty() {
        out = udr(text);
    }
    out
}

/// A table by market whose rows are "market, units", then `groups` groups
/// of "this period, the prior period, % change" (Mid-America's: revenues,
/// expenses, NOI, average effective rent): the dollars of group `which`
/// (from 0) for each market after `header`, up to the total.
pub fn by_market_groups(text: &str, header: &str, groups: usize, which: usize, metric: &'static str) -> Vec<MarketMetric> {
    static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z][A-Za-z.' -]*?, [A-Z]{2}(?:-[A-Z]{2})*) (\d{1,3}(?:,\d{3})*) ").unwrap());
    static GROUP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\$? ?([\d,]+) \$? ?[\d,]+ \(?-?[\d.]+ ?\)? ?%(?: |$)").unwrap());
    let Some(start) = text.find(header) else { return Vec::new() };
    let rest = &text[start..];
    let end = rest.find(" Total ").map_or(rest.len().min(8000), |e| e.min(8000));
    let section = &rest[..rest.floor_char_boundary(end)];
    let mut out = Vec::new();
    for m in NAME.captures_iter(section) {
        let mut at = m.get(0).unwrap().end();
        let mut values = Vec::new();
        for _ in 0..groups {
            let Some(g) = GROUP.captures(&section[at..]) else { break };
            values.push(g[1].replace(',', "").parse::<f64>().ok());
            at += g.get(0).unwrap().end();
        }
        if values.len() != groups { continue }
        let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
        // The first market follows the column headings' last word.
        let market = m[1].trim_start_matches("Chg ").trim_start_matches("Change ").to_string();
        if let (Some(units), Some(Some(v))) = (num(&m[2]), values.get(which)) {
            out.push(MarketMetric { market: market.clone(), name: "units", value: units });
            out.push(MarketMetric { market, name: metric, value: *v });
        }
    }
    out
}

#[cfg(test)]
mod group_tests {
    use super::*;

    #[test]
    fn mid_americas_four_groups() {
        let text = "Average Effective Rent per Unit Units Q3 2026 Q3 2025 % Chg Q3 2026 Q3 2025 % Chg \
            Atlanta, GA 11,434 $ 64,163 $ 64,765 (0.9 )% $ 28,432 $ 27,029 5.2 % $ 35,731 $ 37,736 (5.3 )% $ 1,793 $ 1,793 (0.0 )% \
            Dallas, TX 9,524 51,117 50,428 1.4 % 23,476 22,445 4.6 % 27,641 27,983 (1.2 )% 1,689 1,673 1.0 % Total 1";
        let m = by_market_groups(text, "Average Effective Rent per Unit Units", 4, 3, "average_effective_rent");
        let get = |market: &str| m.iter().find(|x| x.market == market && x.name == "average_effective_rent").map(|x| x.value);
        assert_eq!(get("Atlanta, GA"), Some(1_793.0));
        assert_eq!(get("Dallas, TX"), Some(1_689.0), "{:?}", m);
    }
}

/// Camden's table by market: each row "market, % of NOI, occupancy now and
/// before and the change, average monthly rental rate now and before and
/// the change, revenue per occupied home now and before and the change".
/// The rate, the revenue per home and the occupancy (%) for each market.
pub fn camden(text: &str) -> Vec<MarketMetric> {
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"([A-Z][A-Za-z.,' -]*?) [\d.]+ % ([\d.]+) % [\d.]+ % \(?-?[\d.]+\)? % \$?([\d,]+) \$?[\d,]+ \(?-?[\d.]+\)? % \$?([\d,]+) \$?[\d,]+ \(?-?[\d.]+\)? %"
    ).unwrap());
    let header = "Revenue per Occupied Home (d) Quarterly Results";
    let Some(start) = text.find(header) else { return Vec::new() };
    let rest = &text[start..];
    let end = rest.find(" Total ").map_or(rest.len().min(8000), |e| e.min(8000));
    let section = &rest[..rest.floor_char_boundary(end)];
    let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
    let mut out = Vec::new();
    for r in ROW.captures_iter(section) {
        let market = r[1].trim().trim_start_matches("Growth ").trim().to_string();
        if let (Some(occupancy), Some(rate), Some(revenue)) = (num(&r[2]), num(&r[3]), num(&r[4])) {
            out.push(MarketMetric { market: market.clone(), name: "occupancy", value: occupancy });
            out.push(MarketMetric { market: market.clone(), name: "average_rent", value: rate });
            out.push(MarketMetric { market, name: "revenue_per_occupied_home", value: revenue });
        }
    }
    out
}

#[cfg(test)]
mod camden_tests {
    #[test]
    fn camdens_markets() {
        let text = "Revenue per Occupied Home (d) Quarterly Results (b) Contribution 3Q26 3Q25 Growth 3Q26 3Q25 Growth 3Q26 3Q25 Growth \
            D.C. Metro 15.8 % 96.2 % 96.7 % (0.5) % $2,403 $2,387 0.7 % $2,759 $2,741 0.7 % \
            Houston, TX 11.1 % 95.1 % 94.7 % 0.4 % 1,657 1,658 (0.1) % 1,967 1,963 0.2 % Total 1";
        let m = super::camden(text);
        let get = |market: &str, name: &str| m.iter().find(|x| x.market == market && x.name == name).map(|x| x.value);
        assert_eq!(get("D.C. Metro", "average_rent"), Some(2_403.0));
        assert_eq!(get("Houston, TX", "revenue_per_occupied_home"), Some(1_967.0));
        assert_eq!(get("Houston, TX", "occupancy"), Some(95.1));
    }
}

/// A single-family landlord's portfolio by market (Invitation Homes'):
/// "market, homes, occupancy %, average monthly rent, rent per square foot,
/// % of revenue", markets grouped under regions ("Southeast United States:
/// Atlanta") with subtotal rows, left out. The first such table only.
pub fn single_family(text: &str) -> Vec<MarketMetric> {
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"([A-Z][A-Za-z.' /-]*?) (\d{1,3}(?:,\d{3})*) ([\d.]+) % \$? ?(\d{1,2},\d{3}) \$? ?[\d.]+ [\d.]+ %"
    ).unwrap());
    let Some(first) = ROW.find(text) else { return Vec::new() };
    let section = &text[first.start()..text.floor_char_boundary((first.start() + 6000).min(text.len()))];
    let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
    let mut out = Vec::new();
    for r in ROW.captures_iter(section) {
        let raw = r[1].replace("&#58;", ":");
        let market = raw.rsplit(':').next().unwrap_or(&raw).trim().to_string();
        if market.contains("Subtotal") || market.contains("Total") || market.is_empty() { continue }
        if let (Some(homes), Some(occupancy), Some(rent)) = (num(&r[2]), num(&r[3]), num(&r[4])) {
            out.push(MarketMetric { market: market.clone(), name: "homes", value: homes });
            out.push(MarketMetric { market: market.clone(), name: "occupancy", value: occupancy });
            out.push(MarketMetric { market, name: "average_rent", value: rent });
        }
    }
    out
}

#[cfg(test)]
mod single_family_tests {
    #[test]
    fn invitation_homes_markets() {
        let text = "Jacksonville 2,126 96.9 % 2,210 1.13 2.3 % Florida Subtotal 26,539 95.1 % 2,556 1.36 32.3 % \
            Southeast United States&#58; Atlanta 12,732 94.8 % 2,141 1.03 12.6 % Carolinas 6,254 95.5 % 2,129 1.02 6.3 %";
        let m = super::single_family(text);
        let get = |market: &str| m.iter().find(|x| x.market == market && x.name == "average_rent").map(|x| x.value);
        assert_eq!(get("Atlanta"), Some(2_141.0));
        assert_eq!(get("Jacksonville"), Some(2_210.0));
        assert_eq!(get("Florida Subtotal"), None);
    }
}

/// A percent as a filing writes it, "(0.4)" negative.
fn percent(s: &str) -> Option<f64> {
    let t = s.trim();
    let neg = t.starts_with('(');
    let v = t.trim_matches(|c| c == '(' || c == ')').trim().parse::<f64>().ok()?;
    Some(if neg { -v } else { v })
}

/// American Homes 4 Rent's two tables by market: the average change in
/// rent at renewal, at re-lease (a new tenant) and blended, in percent;
/// and occupancy and the average monthly realized rent. What a landlord
/// gets from keeping a tenant against finding a new one is the lease-term
/// question from the landlord's side.
pub fn amh(text: &str) -> Vec<MarketMetric> {
    static CHANGES: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"([A-Z][A-Za-z.' -]*?, [A-Z]{2}) [\d,]+ \$? ?[\d,]+ [\d.]+ % (\(?-?[\d.]+\)?) % (\(?-?[\d.]+\)?) % (\(?-?[\d.]+\)?) %"
    ).unwrap());
    static RENTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"([A-Z][A-Za-z.' -]*?, [A-Z]{2}) ([\d.]+) % [\d.]+ % \(?-?[\d.]+\)? % \$? ?(\d{1,2},\d{3}) \$? ?[\d,]+ \(?-?[\d.]+\)? %"
    ).unwrap());
    let mut out = Vec::new();
    // The first market follows the column headings' last words.
    let clean = |s: &str| {
        let words: Vec<&str> = s.split_whitespace().collect();
        let skip = words.iter().take_while(|w| matches!(**w, "QTD" | "YTD" | "Change" | "(1)" | "Rent")).count();
        words[skip..].join(" ")
    };
    for r in CHANGES.captures_iter(text) {
        let market = clean(&r[1]);
        for (name, v) in [("rent_change_renewal", &r[2]), ("rent_change_new_lease", &r[3]), ("rent_change_blended", &r[4])] {
            if let Some(v) = percent(v) { out.push(MarketMetric { market: market.clone(), name, value: v }) }
        }
    }
    for r in RENTS.captures_iter(text) {
        let market = clean(&r[1]);
        if let (Some(occupancy), Ok(rent)) = (percent(&r[2]), r[3].replace(',', "").parse::<f64>()) {
            out.push(MarketMetric { market: market.clone(), name: "occupancy", value: occupancy });
            out.push(MarketMetric { market, name: "average_rent", value: rent });
        }
    }
    // A market appears once per table: the first reading of each measure.
    let mut seen = std::collections::HashSet::new();
    out.retain(|m| seen.insert((m.market.clone(), m.name)));
    out
}

#[cfg(test)]
mod amh_tests {
    #[test]
    fn renewals_new_leases_and_rents() {
        let text = "Avg. Blended Change in Rent (1) Atlanta, GA 5,320 $ 235,781 9.4 % 3.2 % (0.4) % 2.1 % Charlotte, NC 3,864 231,042 7.7 % 3.6 % 2.6 % 3.3 % \
            Market 3Q26 QTD 3Q25 QTD Change 3Q26 QTD 3Q25 QTD Change Atlanta, GA 95.4 % 96.3 % (0.9) % $ 2,367 $ 2,330 1.6 % Dallas-Fort Worth, TX 95.9 % 96.4 % (0.5) % 2,381 2,343 1.6 %";
        let m = super::amh(text);
        let get = |market: &str, name: &str| m.iter().find(|x| x.market == market && x.name == name).map(|x| x.value);
        assert_eq!(get("Atlanta, GA", "rent_change_renewal"), Some(3.2));
        assert_eq!(get("Atlanta, GA", "rent_change_new_lease"), Some(-0.4));
        assert_eq!(get("Atlanta, GA", "average_rent"), Some(2_367.0));
        assert_eq!(get("Dallas-Fort Worth, TX", "average_rent"), Some(2_381.0));
    }
}

/// One key for a metro however a source names it: the principal city,
/// lowercase. "Atlanta, GA", "Atlanta", "Atlanta-Sandy Springs-Roswell,
/// GA HUD Metro FMR Area" and Inside Airbnb's "atlanta" all key to
/// "atlanta"; "New York City" and "new-york-city" to "new york". A first
/// cut: HUD's ZIP crosswalk will key places exactly.
#[uniffi::export]
pub fn metro_key(name: &str) -> String {
    // A slug ("new-york-city") spells spaces with hyphens; a name
    // ("Atlanta-Sandy Springs-Roswell", "Dallas-Fort Worth") joins cities
    // with them: the first is principal.
    let slug = !name.contains(' ') && name.chars().all(|c| c.is_ascii_lowercase() || c == '-');
    let lower = if slug { name.replace('-', " ") } else { name.split('-').next().unwrap_or(name).to_lowercase() };
    let lower = lower.replace("&#47;", "/");
    let lower = lower.trim_end_matches(" hud metro fmr area").trim_end_matches(" msa");
    // The principal city: before the state (", ga"), a second city
    // ("dallas/austin", "atlanta sandy springs"), or a suffix.
    let city = lower.split([',', '/']).next().unwrap_or("").trim();
    let city = city.trim_end_matches(" city").trim_end_matches(" metro").trim();
    let aliases = [("d.c.", "washington"), ("washington dc", "washington"), ("dc", "washington"), ("dallas fort worth", "dallas"),
                   ("san francisco bay area", "san francisco"), ("twin cities msa", "minneapolis"), ("clark county nv", "las vegas")];
    let city = aliases.iter().find(|(a, _)| city == *a || city.starts_with(&format!("{} ", a))).map_or(city.to_string(), |(_, k)| k.to_string());
    city.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod key_tests {
    use super::metro_key;

    #[test]
    fn one_key_however_named() {
        assert_eq!(metro_key("Atlanta, GA"), "atlanta");
        assert_eq!(metro_key("Atlanta"), "atlanta");
        assert_eq!(metro_key("new-york-city"), "new york");
        assert_eq!(metro_key("New York City"), "new york");
        assert_eq!(metro_key("Dallas/Austin"), "dallas");
        assert_eq!(metro_key("Dallas-Fort Worth, TX"), "dallas");
        assert_eq!(metro_key("D.C. Metro"), "washington");
        assert_eq!(metro_key("San Francisco"), "san francisco");
        assert_eq!(metro_key("Atlanta-Sandy Springs-Roswell, GA HUD Metro FMR Area"), "atlanta");
        assert_eq!(metro_key("New York - Suburban"), "new york");
    }
}

/// UDR's table by market: "market, homes, % of NOI, occupancy %, revenue
/// per occupied home", the cells written without a space before "%".
pub fn udr(text: &str) -> Vec<MarketMetric> {
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"([A-Z][A-Za-z.' -]*?, [A-Z]{2}) (\d{1,3}(?:,\d{3})*) [\d.]+% ([\d.]+)% \$? ?(\d{1,2},\d{3})"
    ).unwrap());
    let num = |s: &str| s.replace(',', "").parse::<f64>().ok();
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for r in ROW.captures_iter(text) {
        let market = r[1].trim().to_string();
        // The same table repeats for other periods: the first is the quarter.
        if !seen.insert(market.clone()) { continue }
        if let (Some(homes), Some(occupancy), Some(revenue)) = (num(&r[2]), num(&r[3]), num(&r[4])) {
            out.push(MarketMetric { market: market.clone(), name: "homes", value: homes });
            out.push(MarketMetric { market: market.clone(), name: "occupancy", value: occupancy });
            out.push(MarketMetric { market, name: "revenue_per_occupied_home", value: revenue });
        }
    }
    out
}

#[cfg(test)]
mod udr_tests {
    #[test]
    fn udrs_markets() {
        let text = "Orange County, CA 4,201 12.7% 96.7% $ 3,297 3.0% 1.8% San Francisco, CA 3,317 11.1% 97.1% 3,957 9.0% 5.5% \
                    Orange County, CA 4,201 12.7% 96.7% $ 3,290 1.5%";
        let m = super::udr(text);
        let get = |market: &str| m.iter().find(|x| x.market == market && x.name == "revenue_per_occupied_home").map(|x| x.value);
        assert_eq!(get("Orange County, CA"), Some(3_297.0));
        assert_eq!(get("San Francisco, CA"), Some(3_957.0));
    }
}

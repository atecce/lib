//! A filing's inline XBRL (its 10-Q's or 10-K's primary document, as filed
//! since 2019): the facts the statements' totals break down into, which
//! the SEC's company facts leave out because they carry a dimension.
//!
//! Revenue, cost of revenue and operating income by whatever a company
//! tags them on: `product_lines`, the product axis (Apple's iPhone, Mac,
//! iPad, Wearables, Home and Accessories, and Services; Tesla's automotive
//! sales, regulatory credits and leasing, energy, and services); and
//! `dimensional`, every other axis and pair of axes (geography, business
//! segment, product within a geography...). A company tags what it
//! reports and no finer: Tesla no revenue by model, Apple cost only for
//! products and services. Each line is a characteristic a company's own
//! model could take.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use chrono::NaiveDate;
use regex::Regex;

/// What a product line's fact measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Measure {
    Revenue,
    Cost,
    OperatingIncome,
}

impl Measure {
    fn of(concept: &str) -> Option<Measure> {
        Some(match concept {
            "us-gaap:RevenueFromContractWithCustomerExcludingAssessedTax" | "us-gaap:Revenues" | "us-gaap:SalesRevenueNet" => Measure::Revenue,
            "us-gaap:CostOfGoodsAndServicesSold" | "us-gaap:CostOfRevenue" => Measure::Cost,
            "us-gaap:OperatingIncomeLoss" => Measure::OperatingIncome,
            _ => return None,
        })
    }

    /// Its name in a metric's: "revenue", "cost", "income".
    pub fn name(self) -> &'static str {
        match self { Measure::Revenue => "revenue", Measure::Cost => "cost", Measure::OperatingIncome => "income" }
    }
}

/// An axis's short name: "product", "geography", "segment", or its own
/// name less "Axis" ("srt:ConsolidationItemsAxis" → "ConsolidationItems").
fn axis_name(dimension: &str) -> String {
    let local = dimension.rsplit(':').next().unwrap_or(dimension);
    match local {
        "ProductOrServiceAxis" => "product".into(),
        "StatementGeographicalAxis" => "geography".into(),
        "StatementBusinessSegmentsAxis" => "segment".into(),
        _ => local.strip_suffix("Axis").unwrap_or(local).to_string(),
    }
}

/// A member's own name: prefix and "Member" dropped ("aapl:AmericasSegmentMember"
/// → "AmericasSegment", "country:US" → "US").
fn member_name(member: &str) -> String {
    let local = member.rsplit(':').next().unwrap_or(member);
    local.strip_suffix("Member").unwrap_or(local).to_string()
}

/// Every revenue, cost and operating income fact tagged on one or two
/// axes, but for those `product_lines` reads (the product axis alone, or
/// with a business segment), as ProductFacts whose member is the axes and
/// members, by axis: "geography=US", "product=IPhone|segment=AmericasSegment".
pub fn dimensional(html: &str) -> Vec<ProductFact> {
    static CONTEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r#"(?s)<xbrli:context id="([^"]+)">(.*?)</xbrli:context>"#
    ).unwrap());
    static MEMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"dimension="([^"]+)"\s*>\s*([^<\s]+)\s*<"#).unwrap());
    static START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"startDate>\s*(\d{4}-\d\d-\d\d)").unwrap());
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"endDate>\s*(\d{4}-\d\d-\d\d)").unwrap());
    static FACT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<ix:nonFraction\b([^>]*)>(.*?)</ix:nonFraction>"#).unwrap());
    static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([A-Za-z]+)="([^"]*)""#).unwrap());
    static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());

    let mut contexts: HashMap<&str, (String, NaiveDate, NaiveDate)> = HashMap::new();
    for c in CONTEXT.captures_iter(html) {
        let body = c.get(2).unwrap().as_str();
        let mut dims: Vec<(String, String)> = MEMBER.captures_iter(body)
            .map(|m| (axis_name(m.get(1).unwrap().as_str()), member_name(m.get(2).unwrap().as_str()))).collect();
        if dims.is_empty() || dims.len() > 2 { continue }
        let axes: Vec<&str> = dims.iter().map(|(a, _)| a.as_str()).collect();
        // product_lines' own: the product axis alone, or with a segment.
        if axes == ["product"] || (axes.contains(&"product") && axes.contains(&"segment")) { continue }
        dims.sort();
        let date = |re: &Regex| re.captures(body).and_then(|d| NaiveDate::parse_from_str(&d[1], "%Y-%m-%d").ok());
        let (Some(start), Some(end)) = (date(&START), date(&END)) else { continue };
        let key = dims.iter().map(|(a, m)| format!("{}={}", a, m)).collect::<Vec<_>>().join("|");
        contexts.insert(c.get(1).unwrap().as_str(), (key, start, end));
    }
    let mut out: BTreeMap<(String, Measure, NaiveDate, NaiveDate), f64> = BTreeMap::new();
    for f in FACT.captures_iter(html) {
        let attrs: HashMap<&str, &str> = ATTR.captures_iter(f.get(1).unwrap().as_str())
            .map(|a| (a.get(1).unwrap().as_str(), a.get(2).unwrap().as_str())).collect();
        let (Some(name), Some(context)) = (attrs.get("name"), attrs.get("contextRef")) else { continue };
        let Some(measure) = Measure::of(name) else { continue };
        let Some((key, start, end)) = contexts.get(context) else { continue };
        let Some(value) = number(&TAGS.replace_all(f.get(2).unwrap().as_str(), ""), &attrs) else { continue };
        out.entry((key.clone(), measure, *start, *end)).or_insert(value);
    }
    out.into_iter().map(|((member, measure, start, end), value)| ProductFact { member, measure, start, end, value }).collect()
}

/// A product line's revenue or cost over a period: the member's own name,
/// prefix and "Member" dropped ("tsla:AutomotiveSalesMember" →
/// "AutomotiveSales"), from `start` to `end`, both days in.
#[derive(Clone, Debug, PartialEq)]
pub struct ProductFact {
    pub member: String,
    pub measure: Measure,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub value: f64,
}

/// The product lines' revenue and cost in one document, each fact once.
pub fn product_lines(html: &str) -> Vec<ProductFact> {
    static CONTEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r#"(?s)<xbrli:context id="([^"]+)">(.*?)</xbrli:context>"#
    ).unwrap());
    static MEMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"dimension="([^"]+)"\s*>\s*([^<\s]+)\s*<"#).unwrap());
    static START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"startDate>\s*(\d{4}-\d\d-\d\d)").unwrap());
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"endDate>\s*(\d{4}-\d\d-\d\d)").unwrap());
    static FACT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<ix:nonFraction\b([^>]*)>(.*?)</ix:nonFraction>"#).unwrap());
    static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([A-Za-z]+)="([^"]*)""#).unwrap());
    static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());

    // The contexts on the product axis, alone or with a business segment
    // (Alphabet's lines are each within Google Services or Cloud): their
    // member, segment if any, and period.
    let mut contexts: HashMap<&str, (String, Option<String>, NaiveDate, NaiveDate)> = HashMap::new();
    for c in CONTEXT.captures_iter(html) {
        let body = c.get(2).unwrap().as_str();
        let members: Vec<(&str, &str)> = MEMBER.captures_iter(body).map(|m| (m.get(1).unwrap().as_str(), m.get(2).unwrap().as_str())).collect();
        let product = members.iter().find(|(d, _)| d.ends_with(":ProductOrServiceAxis"));
        let segment = members.iter().find(|(d, _)| d.ends_with(":StatementBusinessSegmentsAxis"));
        let Some((_, member)) = product else { continue };
        if members.len() > 1 + segment.is_some() as usize { continue }
        let date = |re: &Regex| re.captures(body).and_then(|d| NaiveDate::parse_from_str(&d[1], "%Y-%m-%d").ok());
        let (Some(start), Some(end)) = (date(&START), date(&END)) else { continue };
        let name = member.rsplit(':').next().unwrap_or(member);
        let name = name.strip_suffix("Member").unwrap_or(name).to_string();
        contexts.insert(c.get(1).unwrap().as_str(), (name, segment.map(|(_, s)| s.to_string()), start, end));
    }
    // A line's own fact where it's tagged alone; else the sum of its
    // segments' (each segment's once).
    let mut alone: BTreeMap<(String, Measure, NaiveDate, NaiveDate), f64> = BTreeMap::new();
    let mut by_segment: BTreeMap<(String, Measure, NaiveDate, NaiveDate), BTreeMap<String, f64>> = BTreeMap::new();
    for f in FACT.captures_iter(html) {
        let attrs: HashMap<&str, &str> = ATTR.captures_iter(f.get(1).unwrap().as_str())
            .map(|a| (a.get(1).unwrap().as_str(), a.get(2).unwrap().as_str())).collect();
        let (Some(name), Some(context)) = (attrs.get("name"), attrs.get("contextRef")) else { continue };
        let Some(measure) = Measure::of(name) else { continue };
        let Some((member, segment, start, end)) = contexts.get(context) else { continue };
        let Some(value) = number(&TAGS.replace_all(f.get(2).unwrap().as_str(), ""), &attrs) else { continue };
        let key = (member.clone(), measure, *start, *end);
        match segment {
            None => { alone.entry(key).or_insert(value); }
            Some(s) => { by_segment.entry(key).or_default().entry(s.clone()).or_insert(value); }
        }
    }
    for (key, segments) in by_segment {
        alone.entry(key).or_insert(segments.values().sum());
    }
    alone.into_iter().map(|((member, measure, start, end), value)| ProductFact { member, measure, start, end, value }).collect()
}

/// An ix:nonFraction's value: its text as formatted ("21,467"; a dash for
/// nothing), times ten to its scale, negative where its sign says.
fn number(text: &str, attrs: &HashMap<&str, &str>) -> Option<f64> {
    let t = text.trim();
    let n: f64 = if attrs.get("format").is_some_and(|f| f.ends_with("fixed-zero") || f.ends_with("zerodash")) || t == "-" || t == "—" {
        0.0
    } else {
        t.replace(',', "").parse().ok()?
    };
    let scale: i32 = attrs.get("scale").and_then(|s| s.parse().ok()).unwrap_or(0);
    let sign = if attrs.get("sign") == Some(&"-") { -1.0 } else { 1.0 };
    Some(sign * n * 10f64.powi(scale))
}

/// Each line's quarters: the three-month periods as filed, and those the
/// longer periods imply (a year less its first nine months: the fourth
/// quarter, which no 10-Q files), as (member, measure, end, value,
/// derived). A period is a quarter when it runs 80 to 100 days.
pub fn quarters(facts: &[ProductFact]) -> Vec<(String, Measure, NaiveDate, f64, bool)> {
    let quarter = |start: NaiveDate, end: NaiveDate| (80..=100).contains(&(end - start).num_days());
    // (member, measure, start) → end → value
    let mut from: BTreeMap<(String, Measure, NaiveDate), BTreeMap<NaiveDate, f64>> = BTreeMap::new();
    for f in facts {
        from.entry((f.member.clone(), f.measure, f.start)).or_default().insert(f.end, f.value);
    }
    let mut out: BTreeMap<(String, Measure, NaiveDate), (f64, bool)> = BTreeMap::new();
    for ((member, measure, start), ends) in &from {
        let mut before: Option<(NaiveDate, f64)> = None;
        for (&end, &value) in ends {
            if quarter(*start, end) {
                out.insert((member.clone(), *measure, end), (value, false));
            } else if let Some((_, total)) = before.filter(|(p, _)| quarter(*p + chrono::Days::new(1), end)) {
                out.entry((member.clone(), *measure, end)).or_insert((value - total, true));
            }
            before = Some((end, value));
        }
    }
    out.into_iter().map(|((member, measure, end), (value, derived))| (member, measure, end, value, derived)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, d).unwrap() }

    const DOC: &str = r#"
<xbrli:context id="c-1"><xbrli:entity><xbrli:identifier scheme="http://www.sec.gov/CIK">0000000001</xbrli:identifier><xbrli:segment><xbrldi:explicitMember dimension="srt:ProductOrServiceAxis">abc:WidgetsMember</xbrldi:explicitMember></xbrli:segment></xbrli:entity><xbrli:period><xbrli:startDate>2026-07-01</xbrli:startDate><xbrli:endDate>2026-09-30</xbrli:endDate></xbrli:period></xbrli:context>
<xbrli:context id="c-2"><xbrli:entity><xbrli:segment><xbrldi:explicitMember dimension="srt:ProductOrServiceAxis">abc:WidgetsMember</xbrldi:explicitMember><xbrldi:explicitMember dimension="srt:StatementGeographicalAxis">country:US</xbrldi:explicitMember></xbrli:segment></xbrli:entity><xbrli:period><xbrli:startDate>2026-07-01</xbrli:startDate><xbrli:endDate>2026-09-30</xbrli:endDate></xbrli:period></xbrli:context>
<xbrli:context id="c-3"><xbrli:entity><xbrli:segment><xbrldi:explicitMember dimension="srt:ProductOrServiceAxis">us-gaap:ServiceMember</xbrldi:explicitMember></xbrli:segment></xbrli:entity><xbrli:period><xbrli:startDate>2026-07-01</xbrli:startDate><xbrli:endDate>2026-09-30</xbrli:endDate></xbrli:period></xbrli:context>
<td><ix:nonFraction unitRef="usd" contextRef="c-1" decimals="-6" name="us-gaap:RevenueFromContractWithCustomerExcludingAssessedTax" format="ixt:num-dot-decimal" scale="6" id="f-1">21,467</ix:nonFraction></td>
<td><ix:nonFraction unitRef="usd" contextRef="c-1" decimals="-6" name="us-gaap:CostOfRevenue" format="ixt:num-dot-decimal" scale="6" id="f-2">17,<span>001</span></ix:nonFraction></td>
<td><ix:nonFraction unitRef="usd" contextRef="c-2" name="us-gaap:Revenues" scale="6">9,000</ix:nonFraction></td>
<td><ix:nonFraction unitRef="usd" contextRef="c-3" name="us-gaap:RevenueFromContractWithCustomerExcludingAssessedTax" scale="6" sign="-">12</ix:nonFraction></td>
<xbrli:context id="c-4"><xbrli:entity><xbrli:segment><xbrldi:explicitMember dimension="us-gaap:StatementBusinessSegmentsAxis">abc:EastMember</xbrldi:explicitMember><xbrldi:explicitMember dimension="srt:ProductOrServiceAxis">abc:GadgetsMember</xbrldi:explicitMember></xbrli:segment></xbrli:entity><xbrli:period><xbrli:startDate>2026-07-01</xbrli:startDate><xbrli:endDate>2026-09-30</xbrli:endDate></xbrli:period></xbrli:context>
<xbrli:context id="c-5"><xbrli:entity><xbrli:segment><xbrldi:explicitMember dimension="us-gaap:StatementBusinessSegmentsAxis">abc:WestMember</xbrldi:explicitMember><xbrldi:explicitMember dimension="srt:ProductOrServiceAxis">abc:GadgetsMember</xbrldi:explicitMember></xbrli:segment></xbrli:entity><xbrli:period><xbrli:startDate>2026-07-01</xbrli:startDate><xbrli:endDate>2026-09-30</xbrli:endDate></xbrli:period></xbrli:context>
<td><ix:nonFraction contextRef="c-4" name="us-gaap:RevenueFromContractWithCustomerExcludingAssessedTax" scale="6">5</ix:nonFraction></td>
<td><ix:nonFraction contextRef="c-5" name="us-gaap:RevenueFromContractWithCustomerExcludingAssessedTax" scale="6">7</ix:nonFraction></td>
"#;

    #[test]
    fn revenue_and_cost_by_product_line() {
        let f = product_lines(DOC);
        assert_eq!(f.len(), 4, "{f:?}");
        let get = |m: &str, x: Measure| f.iter().find(|p| p.member == m && p.measure == x).map(|p| p.value);
        assert_eq!(get("Widgets", Measure::Revenue), Some(21_467e6));
        assert_eq!(get("Widgets", Measure::Cost), Some(17_001e6));
        // A negative, by its sign; the two-dimension context left out.
        assert_eq!(get("Service", Measure::Revenue), Some(-12e6));
        // Tagged only within segments: their sum.
        assert_eq!(get("Gadgets", Measure::Revenue), Some(12e6));
    }

    #[test]
    fn every_other_axis_and_pair() {
        let ctx = |id: &str, dims: &[(&str, &str)]| format!(
            r#"<xbrli:context id="{id}"><xbrli:entity><xbrli:segment>{}</xbrli:segment></xbrli:entity><xbrli:period><xbrli:startDate>2026-07-01</xbrli:startDate><xbrli:endDate>2026-09-30</xbrli:endDate></xbrli:period></xbrli:context>"#,
            dims.iter().map(|(d, m)| format!(r#"<xbrldi:explicitMember dimension="{d}">{m}</xbrldi:explicitMember>"#)).collect::<String>());
        let fact = |id: &str, name: &str, v: &str| format!(r#"<ix:nonFraction contextRef="{id}" name="{name}" scale="6">{v}</ix:nonFraction>"#);
        let doc = [
            ctx("g", &[("srt:StatementGeographicalAxis", "country:US")]),
            ctx("s", &[("us-gaap:StatementBusinessSegmentsAxis", "abc:EastMember")]),
            ctx("pg", &[("srt:ProductOrServiceAxis", "abc:WidgetsMember"), ("srt:StatementGeographicalAxis", "country:CN")]),
            ctx("p", &[("srt:ProductOrServiceAxis", "abc:WidgetsMember")]),
            fact("g", "us-gaap:Revenues", "40"),
            fact("s", "us-gaap:OperatingIncomeLoss", "9"),
            fact("pg", "us-gaap:RevenueFromContractWithCustomerExcludingAssessedTax", "3"),
            fact("p", "us-gaap:Revenues", "50"),
        ].concat();
        let f = dimensional(&doc);
        let got: Vec<(&str, Measure, f64)> = f.iter().map(|x| (x.member.as_str(), x.measure, x.value)).collect();
        assert_eq!(got, vec![
            ("geography=CN|product=Widgets", Measure::Revenue, 3e6),
            ("geography=US", Measure::Revenue, 40e6),
            ("segment=East", Measure::OperatingIncome, 9e6),
        ]);
    }

    #[test]
    fn the_fourth_quarter_from_the_year() {
        let p = |s, e, v| ProductFact { member: "W".into(), measure: Measure::Revenue, start: s, end: e, value: v };
        let facts = vec![
            p(day(2025, 1, 1), day(2025, 3, 31), 10.0),
            p(day(2025, 4, 1), day(2025, 6, 30), 11.0),
            p(day(2025, 1, 1), day(2025, 6, 30), 21.0),
            p(day(2025, 7, 1), day(2025, 9, 30), 12.0),
            p(day(2025, 1, 1), day(2025, 9, 30), 33.0),
            p(day(2025, 1, 1), day(2025, 12, 31), 46.0),
        ];
        let q = quarters(&facts);
        let got: Vec<(NaiveDate, f64, bool)> = q.iter().map(|(_, _, e, v, d)| (*e, *v, *d)).collect();
        assert_eq!(got, vec![(day(2025, 3, 31), 10.0, false), (day(2025, 6, 30), 11.0, false),
                             (day(2025, 9, 30), 12.0, false), (day(2025, 12, 31), 13.0, true)]);
    }
}

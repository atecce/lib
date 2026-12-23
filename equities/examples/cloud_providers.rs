//! cloud_providers: the clouds' revenue and operating income as their
//! segments report them (AWS, Microsoft's Intelligent Cloud and its
//! successor Agents and Infra, Google Cloud, Oracle's cloud
//! infrastructure), the latest quarters; and each company's capital
//! expenditure (purchases of property and equipment), its fiscal years.
//! Figures in billions, as filed.
use equities::companies::{amzn, googl, msft, orcl};

fn bn(v: impl Into<Option<f64>>) -> String {
    v.into().map(|x| format!("{:>7.2}", x / 1e9)).unwrap_or_else(|| "      –".into())
}

fn main() {
    let n = 8;
    println!("AWS (net sales, operating income)");
    let s = amzn::filed::segments();
    for x in &s[s.len().saturating_sub(n)..] {
        println!("  {} {:?} {} {}", x.date, x.p, bn(x.revenue_amazon_web_services_segment), bn(x.operating_income_amazon_web_services_segment));
    }
    println!("Microsoft: Intelligent Cloud, then Agents and Infra (revenue, operating income)");
    let s = msft::filed::segment_revenue();
    for x in &s[s.len().saturating_sub(n)..] {
        println!("  {} {:?} IC {} {}  A&I {} {}", x.date, x.p, bn(x.revenue_intelligent_cloud), bn(x.operating_income_intelligent_cloud),
                 bn(x.revenue_agents_and_infra), bn(x.operating_income_agents_and_infra));
    }
    println!("Google Cloud (revenue, operating income)");
    let s = googl::filed::segment_operating_income();
    for x in &s[s.len().saturating_sub(n)..] {
        println!("  {} {:?} {} {}", x.date, x.p, bn(x.revenue_google_cloud), bn(x.operating_income_google_cloud));
    }
    println!("Oracle: cloud infrastructure (OCI) and applications revenue, of total");
    let s = orcl::filed::revenues_by_offering();
    for x in &s[s.len().saturating_sub(n)..] {
        println!("  {} {:?} OCI {} apps {} of {}", x.date, x.p, bn(x.revenue_cloud_infrastructure), bn(x.revenue_cloud_applications), bn(x.revenue));
    }
    println!("Capital expenditure, fiscal years (year-to-date at each year's end)");
    macro_rules! capex {
        ($name:literal, $m:ident) => {{
            let years: Vec<_> = $m::filed::cash_flow_statements().iter()
                .filter(|c| matches!(c.p, equities::Period::TwelveMonths)).collect();
            let line: Vec<String> = years[years.len().saturating_sub(6)..].iter()
                .map(|c| format!("{} {}", c.date.format("%Y"), bn(c.purchases_related_to_property_and_equipment_and_intangible_assets).trim())).collect();
            println!("  {:<10} {}", $name, line.join("  "));
        }};
    }
    capex!("Amazon", amzn);
    capex!("Microsoft", msft);
    capex!("Alphabet", googl);
    capex!("Oracle", orcl);
}

//! cloud_providers: the clouds side by side (equities::clouds): each
//! provider's cloud segment the last eight quarters, its revenue,
//! operating income and margin; and each company's capex, the same
//! quarters. Billions, as filed (a fourth quarter worked out from its
//! year).
use equities::clouds::{capex, clouds};

fn bn(v: Option<f64>) -> String {
    v.map(|x| format!("{:>7.2}", x / 1e9)).unwrap_or_else(|| "      –".into())
}

fn main() {
    for c in clouds() {
        println!("{} ({})", c.segment, c.ticker);
        for q in &c.quarters[c.quarters.len().saturating_sub(8)..] {
            let margin = q.revenue.zip(q.operating_income).map(|(r, i)| format!("{:>5.1}%", 100.0 * i / r)).unwrap_or_default();
            println!("  {} {} {} {}", q.end, bn(q.revenue), bn(q.operating_income), margin);
        }
    }
    println!("Revenue by line: infrastructure (IaaS and PaaS, as filed), software (SaaS), mixed, on premises");
    for l in equities::clouds::lines() {
        let line: Vec<String> = l.quarters[l.quarters.len().saturating_sub(5)..].iter()
            .map(|(d, v)| format!("{} {}", d.format("%y-%m"), bn(Some(*v)).trim())).collect();
        println!("  {:<6} {:?}: {}\n         {}", l.ticker, l.kind, l.line, line.join("  "));
    }
    println!("Capex, each quarter");
    for x in capex() {
        let line: Vec<String> = x.quarters[x.quarters.len().saturating_sub(8)..].iter()
            .map(|(d, v)| format!("{} {}", d.format("%y-%m"), bn(Some(*v)).trim())).collect();
        println!("  {:<6} {}", x.ticker, line.join("  "));
    }
}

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
    println!("Power: average draw, MW added, capex (this year and last) per MW added, cloud revenue per MW");
    for p in equities::clouds::power() {
        let m = |v: Option<f64>| v.map(|v| format!("{:>7.1}m", v / 1e6)).unwrap_or_else(|| "      –".into());
        println!("  {:<6} {} to {}  {:>6.0} MW  {:>+6.0}  capex {} {}  {}/MW  revenue {}/MW",
                 p.ticker, p.from, p.to, p.average_mw, p.added_mw.unwrap_or(f64::NAN),
                 bn(p.capex).trim(), bn(p.capex_before).trim(), m(p.capex_per_added_mw()), m(p.cloud_revenue_per_mw()));
    }
    println!("Suppliers, each quarter, against the four clouds' capex together");
    let tail = |q: &[(chrono::NaiveDate, f64)]| q[q.len().saturating_sub(8)..].iter()
        .map(|(d, v)| format!("{} {}", d.format("%y-%m"), bn(Some(*v)).trim())).collect::<Vec<_>>().join("  ");
    println!("  {:<38} {}", "capex, the four", tail(&equities::clouds::capex_together()));
    for s in equities::clouds::suppliers() {
        println!("  {:<38} {}", format!("{} {}", s.ticker, s.line), tail(&s.quarters));
    }
}

//! CoreWeave by the megawatt (companies::crwv::economics), quarter by quarter.
fn main() {
    let m = |v: Option<f64>| v.map(|v| format!("{:>6.1}", v / 1e6)).unwrap_or_else(|| "     –".into());
    let b = |v: Option<f64>| v.map(|v| format!("{:>6.1}", v / 1e9)).unwrap_or_else(|| "     –".into());
    let p = |v: Option<f64>| v.map(|v| format!("{:>4.0}%", v * 100.0)).unwrap_or_else(|| "    –".into());
    println!("quarter     rev$bn  op$bn int$bn capex  debt  backlog  MWact MWcon  rev/MW$m debt/MW$m bklg/MWcon$m int%  A    B    C");
    for q in equities::companies::crwv::economics::quarters() {
        println!("{}  {} {} {} {} {} {}  {:>5} {:>5}  {}  {}  {}  {} {} {} {}",
            q.end, b(Some(q.revenue)), b(q.operating_income), b(q.interest), b(q.capex), b(q.debt), b(q.backlog),
            q.active_mw.map_or("–".into(), |v| format!("{v:.0}")), q.contracted_mw.map_or("–".into(), |v| format!("{v:.0}")),
            m(q.revenue_per_active_mw()), m(q.debt_per_active_mw()), m(q.backlog_per_contracted_mw()), p(q.interest_share()),
            p(q.customers[0]), p(q.customers[1]), p(q.customers[2]));
    }
}

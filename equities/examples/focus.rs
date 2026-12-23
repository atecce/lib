//! The focus companies' readings (equities::focus): the trailing four
//! quarters and the latest balance sheet, return on equity and payout.
fn main() {
    let b = |v: Option<f64>| v.map(|v| format!("{:>7.1}", v / 1e9)).unwrap_or_else(|| "      –".into());
    let p = |v: Option<f64>| v.map(|v| format!("{:>5.0}%", v * 100.0)).unwrap_or_else(|| "    –".into());
    println!("ticker to          revenue  income   capex buyback   divid  equity    debt backlog   ROE  paid");
    for r in equities::focus::readings() {
        println!("{:<6} {} {} {} {} {} {} {} {} {} {} {}", r.ticker, r.end.map_or("          ".into(), |d| d.to_string()),
                 b(r.revenue), b(r.net_income), b(r.capex), b(r.buybacks), b(r.dividends), b(r.equity), b(r.debt), b(r.backlog),
                 p(r.return_on_equity()), p(r.paid_out()));
    }
}

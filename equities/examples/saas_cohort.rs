//! The SaaS cohort's last eight quarters: revenue, growth, gross and
//! operating margins, stock compensation and free cash flow as shares of
//! revenue (equities::saas).
fn main() {
    let pct = |v: Option<f64>| v.map(|v| format!("{:>5.0}%", v * 100.0)).unwrap_or_else(|| "    –".into());
    for c in equities::saas::cohort() {
        println!("{}", c.ticker);
        println!("  quarter    revenue  growth  gross    op   sbc   fcf  g+fcf");
        for q in &c.quarters[c.quarters.len().saturating_sub(8)..] {
            println!("  {}  {:>6.2}bn {} {} {} {} {} {}", q.end, q.revenue / 1e9, pct(q.growth), pct(q.gross_margin),
                     pct(q.operating_margin), pct(q.stock_compensation), pct(q.free_cash_flow), pct(q.growth_and_free_cash_flow()));
        }
    }
}

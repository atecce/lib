//! Interest a megawatt-hour, for each company that states its power and
//! files interest expense (characteristics' with_interest): drawn,
//! capacity, and interest over revenue in the power's year.
fn main() {
    let f = |x: Option<f64>, p: usize| x.map(|v| format!("{v:.p$}")).unwrap_or_else(|| "—".into());
    let tickers = ["GOOGL", "MSFT", "ORCL", "AAPL", "META", "AMZN", "EQIX", "DLR", "MU", "TXN", "GFS", "TSM", "INTC", "CRWV", "IREN", "CIFR", "CORZ", "WULF", "APLD", "NVDA", "AVGO", "AMD"];
    println!("{:<6} {:>12} {:>14} {:>10}", "", "$/MWh drawn", "$/MWh capacity", "of revenue");
    for t in tickers {
        let r = equities::focus::reading(Box::leak(t.to_string().into_boxed_str()));
        let (d, c, s) = r.interest_per_mwh();
        println!("{t:<6} {:>12} {:>14} {:>10}", f(d, 1), f(c, 1), s.map(|x| format!("{:.2}%", 100.0 * x)).unwrap_or("—".into()));
    }
}

//! Which companies' power is known on a date (characteristics::power_known_at),
//! capacity and drawn, for a set of tickers.
fn main() {
    let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let tickers: Vec<String> = std::env::args().skip(1).collect();
    let (mut cap, mut drawn) = (0, 0);
    for t in &tickers {
        let p = equities::characteristics::power_known_at(t, date);
        if p.capacity.is_some() { cap += 1 }
        if p.drawn.is_some() { drawn += 1 }
        println!("{t:<6} capacity {:<24} drawn {:?}", format!("{:?}", p.capacity), p.drawn);
    }
    println!("{} tickers: capacity {cap}, drawn {drawn}", tickers.len());
}

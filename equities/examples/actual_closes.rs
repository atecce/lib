//! The compiled closes as traded, a ticker's (AAPL, NVDA, TSLA), as CSV
//! ("YYYY-MM-DD,close"): what the companies' actual_closes() rebuild from
//! the adjusted, for checking against a source's actual closes.
//!
//!     cargo run -p equities --example actual_closes -- AAPL

fn main() {
    let ticker = std::env::args().nth(1).unwrap_or_default().to_uppercase();
    let closes = match ticker.as_str() {
        "AAPL" => equities::companies::aapl::actual_closes(),
        "NVDA" => equities::companies::nvda::actual_closes(),
        "TSLA" => equities::companies::tsla::actual_closes(),
        _ => { eprintln!("usage: actual_closes AAPL|NVDA|TSLA"); std::process::exit(2) }
    };
    for (day, close) in closes {
        println!("{},{close}", equities::prices::date(day));
    }
}

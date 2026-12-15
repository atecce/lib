//! Apple's, NVIDIA's and Tesla's breakdowns (their companies'
//! breakdowns(): what the app charts), one figure per line ("TICKER name
//! date value"), sorted: diff two runs to see what a change reads
//! differently.
//!     cargo run -p equities --example breakdowns
use equities::companies::{aapl, nvda, tsla};

fn main() {
    let mut lines = Vec::new();
    for (ticker, found) in [("AAPL", aapl::breakdowns()), ("NVDA", nvda::breakdowns()), ("TSLA", tsla::breakdowns())] {
        for (name, quarters) in found {
            for (date, value) in quarters {
                lines.push(format!("{ticker} {name} {date} {value}"));
            }
        }
    }
    lines.sort();
    for l in lines { println!("{l}") }
}

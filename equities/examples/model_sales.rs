//! Units by nameplate as the makers' filings state them.
use equities::sources::model_sales::{by, quarterly};
fn main() {
    for (n, m) in [("Model 3/Y", "delivered"), ("Other models", "delivered")] {
        println!("TSLA {n} {m}: {:?}", quarterly("TSLA", n, m));
    }
    for s in by("F").iter().filter(|s| s.scope != "unstated") {
        println!("F {}Q{} {:<16} {:<8} {:<13} {:>8}", s.year, s.quarter, s.nameplate, s.measure, s.scope, s.units);
    }
}

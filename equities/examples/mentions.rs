//! The companies each headline of an RSS file names (equities::mentions),
//! a line each: the tickers, space-separated.
//!
//!     cargo run -p equities --example mentions -- FEED.xml
fn main() {
    let path = std::env::args().nth(1).expect("FEED.xml");
    let xml = std::fs::read_to_string(&path).expect("the feed");
    for h in equities::sources::news::read_yahoo_headlines(&xml) {
        println!("{}", equities::mentions::mentions(h.title).join(" "));
    }
}

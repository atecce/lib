//! A company's news from replies saved to files (no network): Yahoo's RSS
//! and EDGAR's submissions.json, newest first, since a day.
//!
//!     cargo run -p equities --example news -- RSS SUBMISSIONS CIK YYYY-MM-DD
use equities::sources::news::{edgar_news, read_yahoo_headlines};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let rss = std::fs::read_to_string(&a[0]).expect("the RSS");
    let submissions = std::fs::read(&a[1]).expect("the submissions");
    let since = chrono::NaiveDate::parse_from_str(&a[3], "%Y-%m-%d").unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
    let mut all = read_yahoo_headlines(&rss);
    all.extend(edgar_news(a[2].parse().unwrap(), &submissions, since).unwrap());
    all.sort_by(|x, y| y.time.cmp(&x.time));
    for n in all.iter().take(14) {
        println!("{}  {:<14} {}", chrono::DateTime::from_timestamp(n.time, 0).unwrap().format("%Y-%m-%d %H:%M"), n.source, n.title);
    }
    println!("{} in all", all.len());
}

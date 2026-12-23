//! dump_reported: every company read by element, its reported items as Debug: a check that a change of how the figures are stored changes none of them.
fn main() {
    for t in ["NET", "OKTA", "HOOD", "MU", "SNDK", "AVGO", "AMD", "CRWV", "INTU", "IREN", "TWLO", "CRWD", "SPCX", "ORCL", "MSFT", "AMZN", "GOOGL"] {
        println!("{t} {:?}", equities::companies::filed_reported(t));
    }
}

//! A Form 4's XML, read into its line (sources::news::read_form4).
//!
//!     cargo run -p equities --example form4 -- FORM4.xml
fn main() {
    let path = std::env::args().nth(1).expect("FORM4.xml");
    let xml = std::fs::read_to_string(&path).expect("the Form 4");
    println!("{}", equities::sources::news::read_form4(&xml).unwrap_or_else(|| "no owner read".into()));
}

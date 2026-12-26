//! A PDF's text, for reading the law (IRS revenue procedures, statutes):
//! the figures the tax module encodes are checked against the documents
//! that set them.
//!
//!     cargo run -p equities --example pdf_text -- FILE.pdf > FILE.txt

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: pdf_text FILE.pdf")?;
    let bytes = std::fs::read(&path)?;
    print!("{}", pdf_extract::extract_text_from_mem(&bytes)?);
    Ok(())
}

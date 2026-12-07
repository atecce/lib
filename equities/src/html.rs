//! HTML as text: a filing's document (a 10-K, a proxy statement, an
//! earnings release) reduced to its visible words, for the readers that
//! find figures in prose and tables (`labor`, `rent`, `metrics`). A format,
//! not an economic concept; PDFs get their own module when they're read
//! outside the examples.

/// The visible text of an HTML document, whitespace collapsed.
pub fn text(html: &str) -> String {
    let doc = scraper::Html::parse_document(html);
    let mut out = String::with_capacity(html.len() / 4);
    for t in doc.root_element().text() {
        out.push_str(t);
        out.push(' ');
    }
    // Zero-width spaces (UDR fills empty cells with them) aren't
    // whitespace to split_whitespace: drop them first.
    out.replace(['\u{200b}', '\u{200c}', '\u{200d}', '\u{feff}'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn visible_text_whitespace_collapsed() {
        assert_eq!(super::text("<html><body><p>We had <b>5,000</b>\n employees.</p></body></html>"), "We had 5,000 employees.");
    }
}

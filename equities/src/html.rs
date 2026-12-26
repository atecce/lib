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

/// A filing's HTML tables as text: a row a line, its cells split by tabs
/// (the label, then each column's figure as filed: "6,268", "(1,234)",
/// "—"), a blank line after each table. The ground the statement specs
/// read: lib's perl/tables.pl, promoted, byte for byte (the perl crate's
/// test compares them on every cached filing). Bytes in, bytes out, as
/// Perl reads them: older filings aren't UTF-8.
pub fn tables(html: &[u8]) -> Vec<u8> {
    use regex::bytes::Regex;
    use std::sync::LazyLock;
    static TABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is-u)<table\b[^>]*>(.*?)</table>").unwrap());
    static ROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is-u)<tr\b[^>]*>(.*?)</tr>").unwrap());
    static CELL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is-u)<t[dh]\b([^>]*)>(.*?)</t[dh]>").unwrap());
    // Each cell's text: its tags out, its entities in, in this order.
    static CLEAN: LazyLock<Vec<(Regex, &'static [u8])>> = LazyLock::new(|| {
        [
            (r"(?s-u)<[^>]+>", ""),
            (r"(?i-u)&#160;|&nbsp;|&#xa0;|\xc2\xa0", " "),
            (r"(?i-u)&#8217;|&#x2019;|\xe2\x80\x99", "'"),
            (r"(?i-u)&#8212;|&#x2014;|\xe2\x80\x94", "—"),
            // Windows-1252's codes, as older filings write them.
            (r"(?-u)&#(39|039|145|146|8216);", "'"),
            (r"(?-u)&#(147|148|8220|8221);", "\""),
            (r"(?-u)&#150;|&#8211;", "–"),
            (r"(?-u)&#151;", "—"),
            (r"(?-u)&amp;", "&"),
            (r"(?-u)\s+", " "),
            (r"(?-u)^ | $", ""),
        ]
        .into_iter()
        .map(|(re, to)| (Regex::new(re).unwrap(), to.as_bytes()))
        .collect()
    });
    // A parenthesis split from its number: "(1,234" then ")".
    static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u)^\([\d,.]+$").unwrap());
    // A label's footnote marks ("Total inventories (1)") aren't its name.
    static MARKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u)(\s*\(\d\))+$").unwrap());

    static COLSPAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i-u)\bcolspan\s*=\s*["']?(\d+)"#).unwrap());

    let html: Vec<u8> = html.iter().copied().filter(|&b| b != b'\r').collect();
    let mut out = Vec::with_capacity(html.len() / 8);
    for table in TABLE.captures_iter(&html) {
        // Each row's cells with their column (counting colspans), blank
        // cells left out.
        let mut rows: Vec<(Vec<Vec<u8>>, Vec<usize>)> = Vec::new();
        for row in ROW.captures_iter(&table[1]) {
            let (mut cells, mut at): (Vec<Vec<u8>>, Vec<usize>) = (Vec::new(), Vec::new());
            let mut column = 0;
            for cell in CELL.captures_iter(&row[1]) {
                let here = column;
                column += COLSPAN.captures(&cell[1]).and_then(|c| std::str::from_utf8(&c[1]).ok()?.parse().ok()).unwrap_or(1);
                let mut c = cell[2].to_vec();
                for (re, to) in CLEAN.iter() {
                    c = re.replace_all(&c, *to).into_owned();
                }
                if matches!(c.as_slice(), b"" | b"$" | b")" | b"%") {
                    continue;
                }
                if OPEN.is_match(&c) {
                    c.push(b')');
                }
                cells.push(c);
                at.push(here);
            }
            if cells.is_empty() {
                continue;
            }
            if cells.len() > 1 {
                cells[0] = MARKS.replace(&cells[0], &b""[..]).into_owned();
            }
            rows.push((cells, at));
        }
        for cells in placed(&rows) {
            out.extend_from_slice(&cells.join(&b'\t'));
            out.push(b'\n');
        }
        if !rows.is_empty() {
            out.push(b'\n');
        }
    }
    out
}

/// The rows as printed. A row with fewer figures than most of its table's
/// has blank cells: each figure goes under its own column, a blank one
/// printed empty (a line blank this year and filed last is "…\t\t(1,500)",
/// not "…\t(1,500)"), where each of its cells' columns is one of those
/// rows'. Every other row as it is.
fn placed(rows: &[(Vec<Vec<u8>>, Vec<usize>)]) -> Vec<Vec<Vec<u8>>> {
    use std::collections::BTreeMap;
    // The usual count of figures (cells after the label): the most rows',
    // the larger on a tie; and the columns of the first row with that many.
    let mut count: BTreeMap<usize, usize> = BTreeMap::new();
    for (cells, _) in rows.iter().filter(|(c, _)| c.len() > 1) {
        *count.entry(cells.len() - 1).or_default() += 1;
    }
    let usual = count.iter().max_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(b.0))).map(|(k, _)| *k);
    let columns: Vec<usize> = usual
        .and_then(|u| rows.iter().find(|(c, _)| c.len() - 1 == u))
        .map(|(_, at)| at[1..].to_vec())
        .unwrap_or_default();
    rows.iter()
        .map(|(cells, at)| {
            let figures = cells.len() - 1;
            let Some(usual) = usual else { return cells.clone() };
            if figures < 1 || figures >= usual || columns.contains(&at[0]) {
                return cells.clone();
            }
            let j: Vec<Option<usize>> = at[1..].iter().map(|a| columns.iter().position(|c| c == a)).collect();
            let Some(j) = j.into_iter().collect::<Option<Vec<usize>>>() else { return cells.clone() };
            if j.windows(2).any(|w| w[1] <= w[0]) {
                return cells.clone();
            }
            let mut fields = vec![Vec::new(); j[j.len() - 1] + 1];
            for (k, &col) in j.iter().enumerate() {
                fields[col] = cells[k + 1].clone();
            }
            std::iter::once(cells[0].clone()).chain(fields).collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn visible_text_whitespace_collapsed() {
        assert_eq!(super::text("<html><body><p>We had <b>5,000</b>\n employees.</p></body></html>"), "We had 5,000 employees.");
    }

    #[test]
    fn tables_as_tab_separated_rows() {
        let html = b"<table><tr><td>Total inventories (1)</td><td>$</td><td>(1,234</td><td>)</td></tr>\
            <tr><td>Stockholders&#146; equity</td><td>&#151;</td></tr><tr><td></td></tr></table><table></table>";
        assert_eq!(super::tables(html), "Total inventories\t(1,234)\nStockholders' equity\t—\n\n".as_bytes());
    }

    /// A figure under a blank cell stays in its column: last year's, not
    /// this year's.
    #[test]
    fn a_blank_cell_keeps_its_column() {
        let html = b"<table><tr><td colspan=\"2\">Years</td><td>2026</td><td>2025</td></tr>\
            <tr><td>Revenue</td><td></td><td>10</td><td>9</td></tr>\
            <tr><td>Cost</td><td></td><td>4</td><td>3</td></tr>\
            <tr><td>Digital assets bought</td><td></td><td></td><td>(1,500</td><td>)</td></tr></table>";
        assert_eq!(super::tables(html), "Years\t2026\t2025\nRevenue\t10\t9\nCost\t4\t3\nDigital assets bought\t\t(1,500)\n\n".as_bytes());
    }
}

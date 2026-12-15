//! JPMorgan Chase & Co.: the bank Aaron Burr's Manhattan Company (1799)
//! became, through Chase Manhattan (1955), Chemical (1996) and J.P. Morgan
//! (2000). Its filings' statements, as filed, synthesized from their text.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(19617)];
/// It lends and invests its depositors' money.
pub const BUSINESS: crate::company::Business = crate::company::Business::AssetManager;

/// Every 10-Q's and 10-K's statements as filed, synthesized from the
/// filings' text (perl/literals.pl and this module's specs).
pub mod filed;

#[cfg(test)]
mod tests {
    /// Each balance sheet's total assets are its total liabilities and equity.
    #[test]
    fn each_balance_sheet_balances() {
        let sheets: Vec<_> = super::filed::schedules().into_iter().filter(|s| s.name == "balance sheet").collect();
        assert!(sheets.len() >= 30);
        for s in sheets {
            // Labels may carry a footnote letter ("Total assets(a)").
            let starts = |p: &str| s.lines.iter().find(|(l, _)| l.starts_with(p)).map(|(_, v)| *v);
            let (a, l) = (starts("Total assets"), starts("Total liabilities and stockholders' equity"));
            assert!(a.is_some() && a == l, "{}: {:?} against {:?}", s.date, a, l);
        }
    }
}

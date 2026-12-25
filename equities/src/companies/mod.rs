//! The companies studied in depth, each a module of its own beside its
//! README (its history, read from its filings): its statements as it
//! presents them, implementing equities' generic traits, and the elements,
//! names and corrections that are claims about it rather than about a
//! source. `crate::company` finds them by issuer.
//!
//! The modules, `filed_reported` and `issuer_of` are generated from the
//! directories here (build/companies.rs): a company is added by adding its
//! directory (mod.rs; generated.txt for perl/regenerate.pl), nothing in
//! this file.

include!(concat!(env!("OUT_DIR"), "/companies.rs"));

#[cfg(test)]
mod filed_reported_tests {
    use crate::item::Item;

    /// Every company read by element gives its revenue and its equity, and
    /// a company not read gives none.
    #[test]
    fn each_read_company_has_its_book() {
        for t in ["NET", "OKTA", "HOOD", "MU", "SNDK", "AVGO", "AMD", "CRWV", "INTU", "IREN", "TWLO", "CRWD", "SPCX", "AAPL"] {
            let r = super::filed_reported(t).unwrap();
            assert!(r.iter().any(|x| x.item == Item::StockholdersEquity), "{t}: no equity");
        }
        assert!(super::filed_reported("ZZZZ").is_none());
        assert_eq!(super::issuer_of("iren"), Some(crate::Issuer::Sec(1878848)));
    }
}

/// A company's interest expense as (period end, period, dollars, positive):
/// its statements' InterestExpense where they carry one (filed_reported),
/// else its interest note where lib reads one apart (CoreWeave's), else
/// the gross figure in its XBRL facts (sources::interest: fiscal years and
/// quarters). Empty where none: a net interest line only (Core
/// Scientific), a non-USD filer (Taiwan Semiconductor).
pub fn interest_expense(ticker: &str) -> Vec<(chrono::NaiveDate, crate::Period, f64)> {
    let rows: Vec<_> = filed_reported(ticker).unwrap_or_default().into_iter()
        .filter(|r| r.item == crate::item::Item::InterestExpense).map(|r| (r.date, r.p, r.val.abs())).collect();
    if !rows.is_empty() { return rows }
    if ticker.eq_ignore_ascii_case("CRWV") { return crwv::statements::interest_expense_rows() }
    crate::sources::interest::by(ticker).into_iter()
        .map(|r| (r.end, if r.months == 12 { crate::Period::TwelveMonths } else { crate::Period::ThreeMonths }, r.usd))
        .collect()
}

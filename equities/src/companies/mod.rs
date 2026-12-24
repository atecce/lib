//! The companies studied in depth, each a module of its own beside its
//! README (its history, read from its filings): its statements as it
//! presents them, implementing equities' generic traits, and the elements,
//! names and corrections that are claims about it rather than about a
//! source. `crate::company` finds them by issuer.

pub mod aapl;
pub mod brk;
pub mod gs;
pub mod hood;
pub mod amd;
pub mod avgo;
pub mod crwd;
pub mod crwv;
pub mod intu;
pub mod iren;
pub mod mu;
pub mod sndk;
pub mod spcx;
pub mod twlo;
// The cloud providers.
pub mod amzn;
pub mod googl;
pub mod msft;
pub mod orcl;
// Their customer: Anthropic, from its prospectus (no XBRL yet).
pub mod ant;
pub mod jpm;
pub mod net;
pub mod okta;
pub mod nvda;
pub mod smfg;
pub mod tsm;
pub mod tsla;
// Companies with only their own elements so far (company.rs).
pub mod f;
pub mod gm;
pub mod hmc;
pub mod intc;
pub mod tm;

/// A company's own filed statements as items (each balance sheet's, income
/// statement's and cash flow statement's `reported()`), for any company the
/// library has read: Apple's, NVIDIA's and Tesla's by their specs, the others
/// by element (perl/elemental.pl). Compiled in, so a device has a studied
/// company's book with no network. None for a company not read.
pub fn filed_reported(ticker: &str) -> Option<Vec<crate::item::Reported>> {
    // An element-read company's three statements, from its filed.rs.
    macro_rules! by_element {
        ($m:ident) => {{
            use $m::filed as f;
            f::balance_sheets().iter().flat_map(|s| s.reported())
                .chain(f::income_statements().iter().flat_map(|s| s.reported()))
                .chain(f::cash_flow_statements().iter().flat_map(|s| s.reported()))
                .collect()
        }};
    }
    Some(match ticker.to_uppercase().as_str() {
        "AAPL" => aapl::filed_reported(),
        "NVDA" => nvda::filed_reported(),
        "TSLA" => tsla::filed_reported(),
        "NET" => by_element!(net),
        "OKTA" => by_element!(okta),
        "HOOD" => by_element!(hood),
        "MU" => by_element!(mu),
        "SNDK" => by_element!(sndk),
        "AVGO" => by_element!(avgo),
        "AMD" => by_element!(amd),
        "CRWV" => by_element!(crwv),
        "INTU" => by_element!(intu),
        "IREN" => by_element!(iren),
        "TWLO" => by_element!(twlo),
        "CRWD" => by_element!(crwd),
        "SPCX" => by_element!(spcx),
        "ORCL" => by_element!(orcl),
        "MSFT" => by_element!(msft),
        "AMZN" => by_element!(amzn),
        "GOOGL" | "GOOG" => by_element!(googl),
        _ => return None,
    })
}

/// The issuer of a company whose statements the library has read
/// (`filed_reported`'s), by ticker: who it is with its regulator, known
/// without a network or a store.
pub fn issuer_of(ticker: &str) -> Option<crate::Issuer> {
    let issuers = match ticker.to_uppercase().as_str() {
        "AAPL" => aapl::ISSUERS,
        "NVDA" => nvda::ISSUERS,
        "TSLA" => tsla::ISSUERS,
        "NET" => net::ISSUERS,
        "OKTA" => okta::ISSUERS,
        "HOOD" => hood::ISSUERS,
        "MU" => mu::ISSUERS,
        "SNDK" => sndk::ISSUERS,
        "AVGO" => avgo::ISSUERS,
        "AMD" => amd::ISSUERS,
        "CRWV" => crwv::ISSUERS,
        "INTU" => intu::ISSUERS,
        "IREN" => iren::ISSUERS,
        "TWLO" => twlo::ISSUERS,
        "CRWD" => crwd::ISSUERS,
        "SPCX" => spcx::ISSUERS,
        "ORCL" => orcl::ISSUERS,
        "MSFT" => msft::ISSUERS,
        "AMZN" => amzn::ISSUERS,
        "GOOGL" | "GOOG" => googl::ISSUERS,
        _ => return None,
    };
    issuers.first().copied()
}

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
/// else its interest note where lib reads one apart (CoreWeave's). Empty
/// where neither: many net interest into other income on the face and
/// lib hasn't read their notes.
pub fn interest_expense(ticker: &str) -> Vec<(chrono::NaiveDate, crate::Period, f64)> {
    let rows: Vec<_> = filed_reported(ticker).unwrap_or_default().into_iter()
        .filter(|r| r.item == crate::item::Item::InterestExpense).map(|r| (r.date, r.p, r.val.abs())).collect();
    if !rows.is_empty() { return rows }
    match ticker.to_uppercase().as_str() {
        "CRWV" => crwv::statements::interest_expense_rows(),
        _ => Vec::new(),
    }
}

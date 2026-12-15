//! What one company files that no other does, and what its valuation needs:
//! its own XBRL elements (an EDGAR filer's extension tags, `tm_…`, an EDINET
//! filer's, `E02144:…`), its own names for its sections, corrections to its
//! filings' errors, and the figures its valuation reads beyond them, each a
//! stateless function in the company's module. The shared lists in item.rs
//! hold only what anyone may use.
//!
//! Companies are found by issuer, the id their regulator gives them, as each
//! module declares (`ISSUERS`): not by ticker, since a ticker is a listing,
//! and one company can have several (TM and 7203.T, Toyota; BRK-A and BRK-B,
//! Berkshire), and filings belong to the issuer.

use crate::item::{Item, Reported};
use crate::{Issuer, Ticker};

/// The companies that have a module, by their issuers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Company { Aapl, Brk, F, Gm, Gs, Jpm, Nvda, Smfg, Tm, Tsla, Tsm }

fn company(issuer: Issuer) -> Option<Company> {
    use Company::*;
    let modules: [(&[Issuer], Company); 11] = [
        (crate::companies::aapl::ISSUERS, Aapl), (crate::companies::gs::ISSUERS, Gs), (crate::companies::jpm::ISSUERS, Jpm),
        (crate::companies::brk::ISSUERS, Brk), (crate::companies::f::ISSUERS, F), (crate::companies::gm::ISSUERS, Gm),
        (crate::companies::nvda::ISSUERS, Nvda), (crate::companies::smfg::ISSUERS, Smfg), (crate::companies::tm::ISSUERS, Tm),
        (crate::companies::tsla::ISSUERS, Tsla), (crate::companies::tsm::ISSUERS, Tsm),
    ];
    modules.iter().find(|(ids, _)| ids.contains(&issuer)).map(|(_, c)| *c)
}

/// What a company does with its capital, which decides what's worth
/// seeing of it. An operator makes and ships things: its revenue by product
/// line and by geography, the margins it earns on them and its operating
/// income are the company. An asset manager selects a portfolio (its
/// insurers' float, its depositors' money, its own book): what it holds and
/// what that earns are the company, and a product line means little.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Business { Operator, AssetManager }

/// The company's business, as its module declares it (`BUSINESS`).
pub fn business(issuer: Issuer) -> Option<Business> {
    use crate::companies::*;
    Some(match company(issuer)? {
        Company::Aapl => aapl::BUSINESS,
        Company::Nvda => nvda::BUSINESS,
        Company::Tsla => tsla::BUSINESS,
        Company::Brk => brk::BUSINESS,
        Company::Gs => gs::BUSINESS,
        Company::Jpm => jpm::BUSINESS,
        _ => return None,
    })
}

/// The item a company's own element reports, as its module says.
pub fn item(issuer: Issuer, tag: &str) -> Option<Item> {
    match company(issuer)? {
        Company::Tm => crate::companies::tm::item(tag),
        Company::F => crate::companies::f::item(tag),
        Company::Gm => crate::companies::gm::item(tag),
        Company::Nvda => crate::companies::nvda::item(tag),
        Company::Smfg => crate::companies::smfg::item(tag),
        Company::Tsla => crate::companies::tsla::item(tag),
        _ => None,
    }
}

/// The item a company's own name for a section or row reports (Ford's
/// "Ford Credit", GM's "GM Financial", Toyota's "Financing operations"),
/// as its module says.
pub fn label(issuer: Issuer, label: &str) -> Option<Item> {
    match company(issuer)? {
        Company::F => crate::companies::f::label(label),
        Company::Gm => crate::companies::gm::label(label),
        Company::Tm => crate::companies::tm::label(label),
        _ => None,
    }
}


/// How many of a class's shares a cover page's share count for that class
/// is worth in the shares a listing trades (Berkshire's Class A, 1,500 Class
/// B each; `member` is the cover's class, "Class A Common Stock [Member]").
pub fn cover_shares_per(issuer: Issuer, member: &str) -> f64 {
    match company(issuer) {
        Some(Company::Brk) => crate::companies::brk::cover_shares_per(member),
        _ => 1.0,
    }
}

/// A company's corrections to what its filings say, where a filing is
/// wrong (Toyota's 2019 20-F, a digit short of its share count): each in
/// its module, applied to the items as read, before anything is derived.
pub fn correct(issuer: Issuer, items: &mut [Reported]) {
    if company(issuer) == Some(Company::Tm) { crate::companies::tm::correct(items) }
}

/// Another listing of the same company whose reports a listing's valuation
/// also reads: TSMC's Taipei listing, for its quarters in TWD (the 20-F the
/// US listing's EDGAR filings give is annual).
pub fn valued_with(issuer: Issuer) -> Option<Ticker> {
    (company(issuer)? == Company::Tsm).then_some(crate::companies::tsm::TAIPEI)
}

/// Figures a company's valuation needs beyond what it reported in the form
/// the generic valuation reads (crate::valuation::market), from its module;
/// put ahead of the reported items, so on a day both have, these are read.
/// Not facts: for valuation only.
///
/// `series` holds the FRED series the company's valuation needs
/// (`valuation_series`), by ID; the caller reads them. One missing: valued
/// without it.
pub fn valuation_items(issuer: Issuer, items: &[Reported], series: &SeriesById) -> Vec<Reported> {
    match company(issuer) {
        Some(Company::Tsm) => series.get("DEXTAUS").map(|rates| crate::companies::tsm::in_dollars(items, rates.points())).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// FRED series by ID (DEXTAUS, GS10).
pub type SeriesById = std::collections::HashMap<&'static str, stats::Series>;

/// The FRED series a company's valuation needs (for `valuation_items`):
/// TSMC's, the Taiwan dollar's rate (DEXTAUS, TWD per USD).
pub fn valuation_series(issuer: Issuer) -> &'static [&'static str] {
    match company(issuer) {
        Some(Company::Tsm) => &["DEXTAUS"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORD: Issuer = Issuer::Sec(37996);
    const GM: Issuer = Issuer::Sec(1467858);
    const NVIDIA: Issuer = Issuer::Sec(1045810);
    const TESLA: Issuer = Issuer::Sec(1318605);
    const APPLE: Issuer = Issuer::Sec(320193);

    /// The three that ship products are operators; Berkshire, Goldman and
    /// JPMorgan, which select portfolios, asset managers; a company without
    /// a declared business, none.
    #[test]
    fn each_companys_business() {
        use Business::*;
        for (issuer, b) in [(APPLE, Operator), (NVIDIA, Operator), (TESLA, Operator), (Issuer::Sec(1067983), AssetManager),
                            (Issuer::Sec(886982), AssetManager), (Issuer::Sec(19617), AssetManager)] {
            assert_eq!(business(issuer), Some(b), "{issuer:?}");
        }
        assert_eq!(business(FORD), None);
    }

    #[test]
    fn a_companys_own_names_are_its_own() {
        assert_eq!(crate::sources::edgar::labels::label_item(FORD, "Ford Credit"), Some(Item::FinancialServicesRevenue));
        assert_eq!(crate::sources::edgar::labels::label_item(GM, "GM Financial"), Some(Item::FinancialServicesRevenue));
        // Toyota, by its CIK or by its EDINET code: one company.
        assert_eq!(crate::sources::edgar::labels::label_item(Issuer::Sec(1094517), "Sales of products"), Some(Item::AutomotiveRevenue));
        assert_eq!(crate::sources::edinet::labels::label_item(Issuer::edinet("E02144"), "Sales of products"), Some(Item::AutomotiveRevenue));
        // Another company's name means nothing elsewhere.
        assert_eq!(crate::sources::edgar::labels::label_item(GM, "Ford Credit"), None);
        assert_eq!(crate::sources::edgar::labels::label_item(APPLE, "Sales of products"), None);
        // The shared names read the same for everyone.
        assert_eq!(crate::sources::edgar::labels::label_item(GM, "Automotive"), Some(Item::AutomotiveRevenue));
    }

    #[test]
    fn a_companys_own_elements_are_its_own() {
        let tag = "nvda_PurchasesOfPropertyAndEquipmentAndIntangibleAssets";
        assert_eq!(item(NVIDIA, tag), Some(Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets));
        // Not another company's, and not in the shared lists.
        assert_eq!(item(TESLA, tag), None);
        assert_eq!(crate::sources::edgar::elements::element(tag), None);
    }

    #[test]
    fn berkshires_class_a_is_1500_class_b() {
        let brk = Issuer::Sec(1067983);
        assert_eq!(cover_shares_per(brk, "Class A Common Stock [Member]"), 1500.0);
        assert_eq!(cover_shares_per(brk, "Class B Common Stock [Member]"), 1.0);
        assert_eq!(cover_shares_per(GM, "Class A Common Stock [Member]"), 1.0);
    }
}

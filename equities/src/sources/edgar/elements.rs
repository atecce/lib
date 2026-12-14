//! The XBRL elements EDGAR's filings report items with, from the US GAAP
//! taxonomy (FASB's; written without their "us-gaap_" prefix), IFRS's
//! ("ifrs-full_", foreign private issuers' 20-F and 40-F) and SEC's cover
//! page ("dei_"): the items' own (crate::item::Item::tags, in items!). A
//! company's own elements are its module's (company.rs).

use crate::item::Item;

/// The item an element reports and its rank among that item's elements: 0
/// for the most inclusive, so when a statement reports an item twice the
/// total wins over a component (Berkshire tags "Sales and service
/// revenues" with the element other companies use for total revenue, and
/// its total with `Revenues`).
pub fn element(tag: &str) -> Option<(Item, usize)> {
    Item::tagged(tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements() {
        assert_eq!(element("us-gaap_Revenues"), Some((Item::Revenue, 0)));
        assert_eq!(element("us-gaap_RevenuesAbstract"), None);
        assert_eq!(element("nvda_PurchasesOfPropertyAndEquipmentAndIntangibleAssets"), None);
        assert_eq!(element("tsla_Revenues"), None);
        let rank = |t: &str| element(t).unwrap().1;
        assert!(rank("us-gaap_Revenues") < rank("us-gaap_RevenuesNetOfInterestExpense"));
        assert!(rank("us-gaap_RevenueFromContractWithCustomerExcludingAssessedTax")
            < rank("us-gaap_RevenueFromContractWithCustomerIncludingAssessedTax"));
    }
}

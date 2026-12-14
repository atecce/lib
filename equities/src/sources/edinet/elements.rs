//! The XBRL elements EDINET's reports carry items with, from the Financial
//! Services Agency's taxonomies: jppfs (Japanese GAAP's statements), jpigp
//! (IFRS as filed in Japan) and jpcrp (the reports' summary of business
//! results), written "prefix_cor:Name" as the CSV files do: the items' own
//! (crate::item::Item::tags, in items!). A company's own elements are its
//! module's (company.rs).

use crate::item::Item;

/// The item an element reports and its rank among that item's elements: 1
/// for the first (a company's own elements rank 0, ahead of these, as its
/// own word on its own statements). Statements before summaries: Toyota's
/// total revenues over the summary of results.
pub fn element(tag: &str) -> Option<(Item, usize)> {
    Item::tagged(tag).map(|(item, rank)| (item, rank + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statements_before_summaries() {
        let rank = |t: &str| element(t).unwrap().1;
        assert_eq!(element("jppfs_cor:NetSales").map(|e| e.0), Some(Item::Revenue));
        assert!(rank("jpigp_cor:RevenueIFRS") < rank("jpcrp_cor:RevenueIFRSSummaryOfBusinessResults"));
        assert!(element("jppfs_cor:OrdinaryIncome").unwrap().1 >= 1);
    }
}

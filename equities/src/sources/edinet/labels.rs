//! The items EDINET's labels report (項目名, kōmoku-mei, the CSV files'
//! item names, in Japanese), for facts whose element isn't one the items
//! know (sources::edinet::elements): the items' own label regexes (items!,
//! Item::labelled), beside their canonical names. A company's own labels
//! are its module's (company.rs).

use std::str::FromStr;

use crate::item::Item;
use crate::Issuer;

/// The item a report's label reports: the first whose labels match it,
/// else the item it names.
pub fn item(label: &str) -> Option<Item> {
    Item::labelled(label).first().copied().or_else(|| Item::from_str(label.trim()).ok())
}

/// The item a label reports in `issuer`'s reports: the company's own names
/// first, then EDINET's.
pub fn label_item(issuer: Issuer, label: &str) -> Option<Item> {
    crate::company::label(issuer, label).or_else(|| item(label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(item("売上収益"), Some(Item::Revenue)); // uriage shūeki
        assert_eq!(item("のれん"), Some(Item::Goodwill)); // noren
        assert_eq!(item("流動資産合計"), Some(Item::TotalCurrentAssets)); // ryūdō shisan gōkei
    }
}

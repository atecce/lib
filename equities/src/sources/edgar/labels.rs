//! The items EDGAR's printed labels report (its rendered pages' row labels,
//! the Financial_Report workbook's): the items' own label regexes (items!,
//! Item::labelled), beside their canonical names, which statements print
//! too ("Goodwill"). A company's own labels are its module's (company.rs).

use std::str::FromStr;

use crate::item::Item;
use crate::Issuer;

/// The items a statement's label can report, in the items' order: those
/// whose labels match it, else the item it names. Which of them it is, the
/// statement it's printed on decides.
pub fn items(label: &str) -> Vec<Item> {
    let found = Item::labelled(label);
    if !found.is_empty() { return found }
    Item::from_str(label.trim()).ok().into_iter().collect()
}

/// The first item a label can report.
pub fn item(label: &str) -> Option<Item> {
    items(label).first().copied()
}

/// The items a label can report in `issuer`'s filings: the company's own
/// name for it, else EDGAR's.
pub fn label_items(issuer: Issuer, label: &str) -> Vec<Item> {
    match crate::company::label(issuer, label) {
        Some(item) => vec![item],
        None => items(label),
    }
}

/// The first item a label can report in `issuer`'s filings.
pub fn label_item(issuer: Issuer, label: &str) -> Option<Item> {
    label_items(issuer, label).first().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_names() {
        assert_eq!(item("Total net sales"), Some(Item::Revenue));
        assert_eq!(item("  total NET sales "), Some(Item::Revenue));
        assert_eq!(item("Goodwill"), Some(Item::Goodwill));
        assert_eq!(item("Net sales by category"), None);
    }

    /// A wording two statements print: each statement's own item.
    #[test]
    fn a_wording_of_two_statements() {
        assert_eq!(items("Accounts payable"), vec![Item::AccountsPayable, Item::ChangeInAccountsPayable]);
        assert_eq!(items("Inventories").into_iter().find(|i| i.is_cash_flow()), Some(Item::ChangeInInventories));
    }
}

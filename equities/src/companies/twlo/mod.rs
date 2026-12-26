//! Twilio Inc.: a communications platform for developers (messaging, voice,
//! email through its APIs, priced by use) and a customer data platform
//! (Segment). Its filings' statements, as filed, read by their XBRL elements
//! (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1447669)];
/// It makes and sells its own products and services.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

/// Its capital expenditure, each year to date (dollars spent, positive):
/// mostly software it develops for itself (capitalized), with purchases
/// of property and equipment where it files them.
pub fn capex() -> Vec<(chrono::NaiveDate, crate::Period, f64)> {
    filed::cash_flow_statements().iter().map(|s| {
        (s.date, s.p, s.payments_to_develop_software.abs() + s.purchases_related_to_property_and_equipment_and_intangible_assets.map_or(0.0, f64::abs))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::filed::{balance_sheets, cash_flow_statements, income_statements};

    /// Its statements read, every one; and wherever a balance sheet files
    /// both, its assets are its liabilities and equity (to the million).
    #[test]
    fn its_statements_read_and_balance() {
        assert!(!income_statements().is_empty() && !cash_flow_statements().is_empty());
        let sheets = balance_sheets();
        assert!(!sheets.is_empty());
        for s in sheets {
            let (a, l): (Option<f64>, Option<f64>) = (s.total_assets.into(), s.liabilities_and_stockholders_equity.into());
            if let (Some(a), Some(l)) = (a, l) { assert!((a - l).abs() <= 1_000_000.0, "{}: {a} against {l}", s.date) }
        }
    }
}

/// Its people from its insiders' Form 4s (perl/people_rs.pl).
pub mod people;

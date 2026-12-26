//! Intuit Inc.: financial software (TurboTax, QuickBooks, Credit Karma,
//! Mailchimp). Its filings' statements, as filed, read by their XBRL elements
//! (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(896878)];
/// It makes and sells its own products and services.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

/// Its cost of revenue, each period: filed in parts, never in sum (the
/// cost of its services, of its products and other, and the amortization
/// of acquired technology), so the parts added up; or the sum where a
/// filing gives one. Only where both the services' and the products'
/// parts are read: the 10-Ks of fiscal 2024 and 2025 file their services'
/// cost under another element (what's read there, $68m, is a part of it),
/// so their years, and the fourth quarters taken from them, have none.
pub fn cost_of_revenue() -> Vec<(chrono::NaiveDate, crate::Period, f64)> {
    filed::income_statements().iter().filter_map(|s| {
        let sum = s.cost_of_revenue.or_else(|| {
            let (svc, prod) = (s.cost_of_revenue_service?, s.cost_of_revenue_product_and_other?);
            Some(svc + prod + s.cost_of_goods_and_services_sold_amortization.unwrap_or(0.0))
        })?;
        Some((s.date, s.p, sum))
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

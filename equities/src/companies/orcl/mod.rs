//! Oracle Corporation: its database and enterprise applications, and
//! Oracle Cloud Infrastructure (OCI), the cloud it rents to AI labs by the
//! gigawatt. Its fiscal year ends May 31. Its filings' statements, as
//! filed, read by their XBRL elements (perl/elemental.pl): no spec of its
//! own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1341439)];
/// It makes and sells its own products and services.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

/// Its commitments beyond the balance sheet at its latest filing, as its
/// leases note states them (US$): (what, to whom, the amount, whether a
/// guarantee). Leases signed and not yet commenced ($263bn at 30 November
/// 2026, 15 to 19 years), unconditional purchase obligations, and its
/// guarantees of its landlords' borrowing where it states them.
pub fn commitments() -> (Option<chrono::NaiveDate>, Vec<(&'static str, &'static str, f64, bool)>) {
    let leases = filed::lease_commitments();
    let Some(l) = leases.last() else { return (None, Vec::new()) };
    let mut out = vec![("operating leases not yet commenced", "Oracle's landlords", l.lessee_operating_lease_lease_not_yet_commenced_lease_commitments, false)];
    // The purchase obligations' latest total: the leases note's, or its
    // schedule's where that's later.
    let purchases = filed::purchase_obligations().last().map(|p| (p.date, p.unrecorded_unconditional_purchase_obligation_balance_sheet_amount))
        .filter(|p| p.0 >= l.date).map(|p| p.1)
        .or(l.unrecorded_unconditional_purchase_obligation_balance_sheet_amount);
    if let Some(p) = purchases { out.push(("unconditional purchase obligations", "Oracle's suppliers", p, false)) }
    if let Some(g) = leases.iter().rev().find_map(|x| x.lessee_operating_lease_lease_guarantee_of_lessor_borrowing) {
        out.push(("guarantees of its landlords' borrowing", "Oracle's landlords' lenders", g, true));
    }
    (Some(l.date), out)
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

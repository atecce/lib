//! Advanced Micro Devices, Inc.: processors and accelerators (CPUs, GPUs,
//! data-center AI chips). Its filings' statements, as filed, read by their
//! XBRL elements (perl/elemental.pl): no spec of its own.

/// Who it is with the regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(2488)];
/// It makes and sells its own products and services.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

/// Its statements, typed.
pub mod statements;
pub use statements::{BalanceSheet, CashFlowStatement, IncomeStatement};

/// Every 10-Q's and 10-K's statements as filed, read by element.
pub mod filed;

/// Its segments, its 10-Qs' tags corrected. The 10-Qs of 2024 (and the
/// 2023 quarters they compare with) tag three segments' figures with the
/// wrong members: Gaming's under Data Center, Data Center's under Client,
/// Client's under Gaming (Embedded right). The first quarter of 2024's
/// shows it: AMD reported Data Center $2,337m, Client $1,368m, Gaming
/// $922m; its 10-Q tags 922 Data Center, 2,337 Client, 1,368 Gaming. Its
/// 10-Ks tag them right, so a year's figures stay as filed.
pub fn segments() -> Vec<filed::Segments> {
    use chrono::NaiveDate;
    let (from, to) = (NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(), NaiveDate::from_ymd_opt(2024, 9, 30).unwrap());
    filed::segments().iter().map(|s| {
        let mut s = s.clone();
        if s.p != crate::Period::TwelveMonths && s.date >= from && s.date <= to {
            (s.revenue_data_center, s.revenue_client, s.revenue_gaming) = (s.revenue_client, s.revenue_gaming, s.revenue_data_center);
            (s.operating_income_data_center, s.operating_income_client, s.operating_income_gaming) =
                (s.operating_income_client, s.operating_income_gaming, s.operating_income_data_center);
        }
        s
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

    /// Its Data Center as reported, its 10-Qs' tags corrected: $2,337m in
    /// the first quarter of 2024, $1,295m a year before.
    #[test]
    fn data_center_as_reported() {
        let at = |y, m, d| super::segments().into_iter()
            .find(|s| s.date == chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap() && s.p == crate::Period::ThreeMonths)
            .and_then(|s| s.revenue_data_center);
        assert_eq!(at(2024, 3, 30), Some(2_337_000_000.0));
        assert_eq!(at(2023, 4, 1), Some(1_295_000_000.0));
    }
}

/// Its people from its insiders' Form 4s (perl/people_rs.pl).
pub mod people;

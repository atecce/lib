//! Tesla's net investment in sales-type leases (its leases note, as lessor:
//! vehicles and energy products), each balance sheet day, as filed: the
//! gross receivables, less unearned interest and the allowance for credit
//! losses, and where the net sits; read by lease_receivables.spec into
//! filed_lease_receivables.rs.

use chrono::NaiveDate;

/// Net investment in sales-type leases at a day (dollars): unearned
/// interest and the allowance negative, as filed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeaseReceivables {
    pub date: NaiveDate,
    pub gross: f64,
    pub unearned_interest: f64,
    pub allowance: Option<f64>,
    pub net: f64,
    pub current: f64,
    pub non_current: f64,
}

impl LeaseReceivables {
    /// Whether the gross less interest and allowance is the net, and the
    /// net is what's current and not.
    pub fn adds_up(&self) -> bool {
        (self.gross + self.unearned_interest + self.allowance.unwrap_or(0.0) - self.net).abs() <= 1.5e6
            && (self.current + self.non_current - self.net).abs() <= 1.5e6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every day adds up, and December 31, 2025 is as filed: gross $259m,
    /// unearned interest ($14m), allowance ($5m), net $240m, $130m current,
    /// $110m not.
    #[test]
    fn net_investment() {
        let all = super::super::filed_lease_receivables::lease_receivables();
        assert!(all.len() >= 15, "{}", all.len());
        assert!(all.iter().all(|l| l.adds_up()), "{:?}", all.iter().filter(|l| !l.adds_up()).collect::<Vec<_>>());
        let d = all.iter().find(|l| l.date == NaiveDate::from_ymd_opt(2025, 12, 31).unwrap()).unwrap();
        assert_eq!((d.gross, d.unearned_interest, d.allowance, d.net, d.current, d.non_current), (259e6, -14e6, Some(-5e6), 240e6, 130e6, 110e6));
    }
}

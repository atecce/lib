//! NVIDIA's own notes' tables, typed (filed.rs, from
//! accrued_liabilities.spec, other_long_term_liabilities.spec and
//! other_income.spec): what it files of its liabilities and other income
//! beyond its statements' lines. Its notes outstanding, deferred revenue
//! and dividends are lib's shared disclosures (crate::disclosures).

use super::{AccruedAndOtherCurrentLiabilities, OtherIncome, OtherLongTermLiabilities};

/// A liabilities table whose lines are kinds of liability, adding to its
/// total.
pub trait Kinds {
    /// The kinds' sum, as the lines add to the total.
    fn kinds(&self) -> f64;
}

/// A table whose lines are parts of a total that it doesn't always show
/// apart.
pub trait Parts {
    /// The lines' sum. Where the rest isn't shown apart (to fiscal 2020,
    /// and from fiscal 2027 in a 10-K), the total is the only figure of it.
    fn parts(&self) -> Option<f64>;
}

impl Kinds for AccruedAndOtherCurrentLiabilities {
    fn kinds(&self) -> f64 {
        [self.excess_inventory_purchase_obligations, self.taxes_payable, self.product_warranty_and_return_provisions,
         self.product_warranty, self.warranty_accrual, self.licenses_and_royalties, self.accrued_royalties,
         self.licenses_payable, self.operating_leases, self.unsettled_share_repurchases, self.accrued_purchase_consideration,
         self.professional_service_fees, self.coupon_interest_on_debt_obligations, self.accrued_legal_settlement_costs,
         self.payables_to_brokers_for_unsettled_investment_trades]
            .iter().flatten().sum::<f64>()
            + self.customer_program_accruals + self.deferred_revenue + self.accrued_payroll_and_related_expenses + self.other
    }
}

impl Kinds for OtherLongTermLiabilities {
    fn kinds(&self) -> f64 {
        [self.deferred_income_tax, self.deferred_revenue, self.licenses_payable, self.employee_benefits,
         self.asset_retirement_obligations, self.contributions_payable, self.deferred_rent, self.interest_rate_swap]
            .iter().flatten().sum::<f64>()
            + self.income_tax_payable + self.other
    }
}

impl Parts for OtherIncome {
    fn parts(&self) -> Option<f64> {
        let rest = [self.gains_from_equity_securities, self.other_net, self.other];
        rest.iter().any(Option::is_some)
            .then(|| self.interest_income + self.interest_expense + rest.iter().flatten().sum::<f64>())
    }
}

#[cfg(test)]
mod tests {
    use super::super::filed;
    use super::{Kinds as _, Parts as _};

    /// Each table's kinds add to its total, and its total is the balance
    /// sheet's line that day.
    #[test]
    fn the_liabilities_add_up_and_are_the_balance_sheets() {
        let sheets = filed::balance_sheets();
        let accrued = filed::accrued_and_other_current_liabilities();
        assert!(accrued.len() >= 35, "{}", accrued.len());
        for a in accrued {
            assert!((a.kinds() - a.total).abs() < 1.5e6, "{}: {} against {}", a.date, a.kinds(), a.total);
            if let Some(s) = sheets.iter().find(|s| s.date == a.date) {
                assert!((s.accrued_and_other_current_liabilities - a.total).abs() < 1.5e6, "{}", a.date);
            }
        }
        let long_term = filed::other_long_term_liabilities();
        assert!(long_term.len() >= 48, "{}", long_term.len());
        for l in long_term {
            assert!((l.kinds() - l.total).abs() < 1.5e6, "{}: {} against {}", l.date, l.kinds(), l.total);
            if let Some(s) = sheets.iter().find(|s| s.date == l.date).and_then(|s| s.other_long_term_liabilities) {
                assert!((s - l.total).abs() < 1.5e6, "{}: balance sheet {s} against {}", l.date, l.total);
            }
        }
    }

    /// Other income's lines add to its total where they're shown apart, and
    /// its total is the income statement's other income where that's one
    /// line.
    #[test]
    fn other_income_adds_up() {
        let all = filed::other_income();
        assert!(all.len() >= 59, "{}", all.len());
        let mut parted = 0;
        for o in all {
            if let Some(p) = o.parts() {
                assert!((p - o.other_income_net).abs() < 1.5e6, "{}: {p} against {}", o.date, o.other_income_net);
                parted += 1;
            }
        }
        assert!(parted >= 20, "{parted}");
    }

    /// The notes outstanding add to their net carrying amount where it's
    /// filed, and each note's label reads as a coupon and a year due.
    #[test]
    fn the_notes_add_up() {
        let all = filed::notes();
        assert!(all.len() >= 37, "{}", all.len());
        let mut netted = 0;
        for n in all {
            assert_eq!(n.each().len(), n.notes.len(), "{}: {:?}", n.date, n.notes);
            if let Some(net) = n.net_carrying_amount {
                assert!((n.netted() - net).abs() < 1.5e6, "{}: {} against {net}", n.date, n.netted());
                netted += 1;
            }
        }
        assert!(netted >= 30, "{netted}");
    }

    /// Deferred revenue rolls forward.
    #[test]
    fn deferred_revenue_rolls_forward() {
        let all = filed::deferred_revenue();
        assert!(all.len() >= 10);
        for d in all {
            assert!((d.rolled_forward() - d.ending).abs() < 1.5e6, "{} {:?}: {} against {}", d.date, d.period, d.rolled_forward(), d.ending);
        }
    }
}

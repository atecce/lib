//! CoreWeave a quarter at a time, by the megawatt: its revenue, interest
//! and capex beside the capacity it has active and contracted (energy.rs),
//! its debt (the balance sheet's, recourse and not), its backlog
//! (sources::backlog) and its largest customers' shares of its revenue
//! (customers A, B and C as it names them; it doesn't say who). The
//! figures for setting it beside IREN (iren::ai_cloud), whose recent
//! contracts it prices at $20m to $40m a year per IT megawatt.

use chrono::NaiveDate;

use crate::clouds::{quarterly, quarters_of_ytd};
use crate::Period;

use super::filed;

/// A quarter's figures (dollars; megawatts; shares as fractions).
#[derive(Clone, Debug, PartialEq)]
pub struct Quarter {
    pub end: NaiveDate,
    pub revenue: f64,
    pub operating_income: Option<f64>,
    /// Interest on its debt, after what it capitalized.
    pub interest: Option<f64>,
    pub capex: Option<f64>,
    /// Recourse and non-recourse, current and not, at the quarter's end.
    pub debt: Option<f64>,
    pub active_mw: Option<f64>,
    pub contracted_mw: Option<f64>,
    pub backlog: Option<f64>,
    /// Customers A, B and C's shares of the quarter's revenue.
    pub customers: [Option<f64>; 3],
}

impl Quarter {
    /// The quarter's revenue a year, per megawatt active at its end.
    pub fn revenue_per_active_mw(&self) -> Option<f64> { Some(self.revenue * 4.0 / self.active_mw.filter(|&m| m > 0.0)?) }
    /// Interest as a share of revenue.
    pub fn interest_share(&self) -> Option<f64> { Some(self.interest? / self.revenue) }
    /// Debt per megawatt active.
    pub fn debt_per_active_mw(&self) -> Option<f64> { Some(self.debt? / self.active_mw.filter(|&m| m > 0.0)?) }
    /// Backlog per megawatt contracted.
    pub fn backlog_per_contracted_mw(&self) -> Option<f64> { Some(self.backlog? / self.contracted_mw.filter(|&m| m > 0.0)?) }
}

/// Within a few days (quarter ends, filing dates).
fn near(a: NaiveDate, b: NaiveDate) -> bool { (a - b).num_days().abs() <= 7 }

/// Its quarters, oldest first.
pub fn quarters() -> Vec<Quarter> {
    let income = filed::income_statements();
    let revenue = quarterly(&income.iter().map(|s| (s.date, s.p, Some(s.revenue))).collect::<Vec<_>>());
    let operating = quarterly(&income.iter().map(|s| (s.date, s.p, Some(s.operating_income))).collect::<Vec<_>>());
    let interest = quarterly(&filed::interest_expense().iter().map(|s| (s.date, s.p, Some(s.interest_expense_debt))).collect::<Vec<_>>());
    let capex = quarters_of_ytd(&filed::cash_flow_statements().iter()
        .map(|s| (s.date, s.p, s.purchases_related_to_property_and_equipment_and_intangible_assets.abs())).collect::<Vec<_>>());
    let sheets = filed::balance_sheets();
    let energy = super::energy::readings();
    let backlog = crate::sources::backlog::of("CRWV");
    let shares = filed::customer_concentration();
    let mw = |d: NaiveDate, scope: &str| energy.iter().find(|r| near(r.to, d) && r.scope.ends_with(scope)).and_then(|r| r.capacity_mw);
    revenue.iter().filter_map(|&(d, r)| r.map(|r| (d, r))).map(|(d, r)| {
        let at = |q: &[(NaiveDate, Option<f64>)]| q.iter().find(|x| near(x.0, d)).and_then(|x| x.1);
        let share = shares.iter().find(|s| near(s.date, d) && s.p == Period::ThreeMonths);
        Quarter {
            end: d, revenue: r,
            operating_income: at(&operating),
            interest: at(&interest),
            capex: capex.iter().find(|x| near(x.0, d)).map(|x| x.1),
            debt: sheets.iter().find(|s| near(s.date, d)).and_then(|s| {
                // Recourse and not since 2026; current and long-term before.
                let parts = [s.recourse_debt_current, s.non_recourse_debt_current, s.recourse_debt_non_current, s.non_recourse_debt_non_current];
                let before = [s.short_term_debt, s.long_term_debt];
                if parts.iter().any(|p| p.is_some()) { Some(parts.iter().flatten().sum()) }
                else if before.iter().any(|p| p.is_some()) { Some(before.iter().flatten().sum()) }
                else { None }
            }),
            active_mw: mw(d, "active"),
            contracted_mw: mw(d, "contracted"),
            backlog: backlog.iter().find(|b| near(b.end, d)).map(|b| b.usd),
            customers: [share.map(|s| s.concentration_risk_percentage1_customer_a),
                        share.and_then(|s| s.concentration_risk_percentage1_customer_b),
                        share.and_then(|s| s.concentration_risk_percentage1_customer_c)],
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The third quarter of 2026: 1.7 GW active, 4.6 GW contracted; its
    /// largest customer 24% of revenue, down from 67% a year before.
    #[test]
    fn by_the_megawatt() {
        let q = quarters();
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let last = q.iter().find(|x| x.end == day(2026, 9, 30)).unwrap();
        assert_eq!((last.active_mw, last.contracted_mw), (Some(1_700.0), Some(4_600.0)));
        assert_eq!(last.customers[0], Some(0.24));
        assert!(last.revenue_per_active_mw().is_some() && last.debt_per_active_mw().is_some() && last.interest_share().is_some());
        assert_eq!(q.iter().find(|x| x.end == day(2025, 9, 30)).unwrap().customers[0], Some(0.67));
    }
}

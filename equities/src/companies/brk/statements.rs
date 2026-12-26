//! Berkshire Hathaway's statements in every 10-Q and 10-K since 2018: as
//! filed (filed.rs, from income_statement.spec, assets.spec,
//! liabilities.spec and cash_flow_statement.spec: each line, the totals it
//! prints among them), and composed into its two segments (the module's
//! BalanceSheet, IncomeStatement, CashFlowStatement, whose every total is
//! its parts'), the one checked against the other. And as breakdowns, for
//! the asset manager's page: its assets by kind, and its float by kind.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

use super::filed;
use super::filed::{AssetsAsFiled, CashFlowsAsFiled, IncomeStatementAsFiled, LiabilitiesAsFiled};
use super::{BalanceSheet, CashFlowStatement, IncomeStatement, InsuranceAndOtherBalanceSheet, InsuranceAndOtherEarnings,
            RailroadUtilitiesAndEnergyBalanceSheet, RailroadUtilitiesAndEnergyEarnings};

/// A filing's balance sheet, its two tables composed into its segments.
pub fn balance_sheet(a: &AssetsAsFiled, l: &LiabilitiesAsFiled) -> BalanceSheet {
    BalanceSheet {
        date: a.date,
        insurance_and_other: InsuranceAndOtherBalanceSheet {
            cash_and_cash_equivalents: a.cash_and_cash_equivalents,
            short_term_investments_in_treasury_bills: a.treasury_bills,
            investments_in_fixed_maturity_securities: a.fixed_maturity_securities,
            investments_in_equity_securities: a.equity_securities,
            equity_method_investments: a.equity_method_investments,
            loans_and_finance_receivables: a.loans_and_finance_receivables,
            other_receivables: a.other_receivables,
            inventories: a.inventories,
            property_plant_and_equipment: a.property_plant_and_equipment,
            equipment_held_for_lease: a.equipment_held_for_lease,
            goodwill: a.goodwill,
            other_intangible_assets: a.other_intangible_assets,
            deferred_charges_retroactive_reinsurance: a.deferred_charges_retroactive_reinsurance,
            other_assets: a.other,
            unpaid_losses_and_loss_adjustment_expenses: l.unpaid_losses,
            unpaid_losses_and_loss_adjustment_expenses_retroactive_reinsurance: l.unpaid_losses_retroactive_reinsurance.unwrap_or(0.0),
            unearned_insurance_premiums: l.unearned_premiums,
            life_annuity_and_health_insurance_benefits: l.life_annuity_and_health_benefits,
            other_insurance_policyholder_liabilities: l.other_policyholder_liabilities,
            accounts_payable_accruals_and_other_liabilities: l.accounts_payable_and_other_liabilities,
            payable_for_purchase_of_treasury_bills: l.treasury_bills_payable.unwrap_or(0.0),
            aircraft_repurchase_liabilities_and_unearned_lease_revenues: l.aircraft_repurchase_and_unearned_lease_revenues,
            notes_payable_and_other_borrowings: l.notes_payable_and_other_borrowings,
            derivative_contract_liabilities: l.derivative_contract_liabilities.unwrap_or(0.0),
        },
        railroad_utilities_and_energy: RailroadUtilitiesAndEnergyBalanceSheet {
            cash_and_cash_equivalents: a.railroad_utilities_and_energy_cash,
            receivables: a.railroad_utilities_and_energy_receivables,
            property_plant_and_equipment: a.railroad_utilities_and_energy_property,
            goodwill: a.railroad_utilities_and_energy_goodwill,
            regulatory_assets: a.regulatory_assets,
            other_assets: a.railroad_utilities_and_energy_other,
            accounts_payable_accruals_and_other_liabilities: l.railroad_utilities_and_energy_payables,
            regulatory_liabilities: l.regulatory_liabilities,
            notes_payable_and_other_borrowings: l.railroad_utilities_and_energy_borrowings,
        },
        income_taxes_principally_deferred: l.income_taxes_principally_deferred,
        common_stock_at_par_value: l.common_stock,
        capital_in_excess_of_par_value: l.capital_in_excess_of_par,
        accumulated_other_comprehensive_income: l.accumulated_other_comprehensive_income,
        retained_earnings: l.retained_earnings,
        treasury_stock_at_cost: l.treasury_stock,
        noncontrolling_interests: l.noncontrolling_interests,
        redeemable_noncontrolling_interests: l.redeemable_noncontrolling_interests.unwrap_or(0.0),
    }
}

/// A filing's statement of earnings composed into its segments: its
/// derivative gains (apart to 2019) among its investment gains, as it has
/// counted them since.
pub fn income_statement(s: &IncomeStatementAsFiled) -> IncomeStatement {
    IncomeStatement {
        date: s.date,
        p: s.p,
        insurance_and_other: InsuranceAndOtherEarnings {
            insurance_premiums_earned: s.insurance_premiums_earned,
            sales_and_service_revenues: s.sales_and_service_revenues,
            leasing_revenues: s.leasing_revenues,
            interest_dividend_and_other_investment_income: s.interest_dividend_and_other_investment_income,
            insurance_losses_and_loss_adjustment_expenses: s.insurance_losses,
            life_annuity_and_health_insurance_benefits: s.life_annuity_and_health_benefits,
            insurance_underwriting_expenses: s.insurance_underwriting_expenses,
            cost_of_sales_and_services: s.cost_of_sales_and_services,
            cost_of_leasing: s.cost_of_leasing,
            selling_general_and_administrative_expenses: s.selling_general_and_administrative,
            interest_expense: s.insurance_and_other_interest_expense,
        },
        railroad_utilities_and_energy: RailroadUtilitiesAndEnergyEarnings {
            railroad_transportation_revenues: s.railroad_revenues,
            utility_and_energy_operating_revenues: s.utilities_and_energy_revenues,
            service_revenues_and_other_income: s.service_revenues_and_other_income,
            freight_rail_transportation_expenses: s.railroad_expenses,
            utilities_and_energy_cost_of_sales_and_other_expenses: s.utilities_and_energy_costs,
            other_expenses: s.other_expenses,
            interest_expense: s.railroad_utilities_and_energy_interest_expense,
        },
        investment_gains: s.investment_gains + s.derivative_gains.unwrap_or(0.0),
        equity_method_earnings: s.equity_method_earnings,
        income_tax_expense: s.income_tax_expense,
        earnings_attributable_to_noncontrolling_interests: s.noncontrolling_interests,
        goodwill_and_intangible_impairments: s.goodwill_and_intangible_impairments.unwrap_or(0.0),
    }
}

/// A filing's cash flows, composed.
pub fn cash_flow_statement(c: &CashFlowsAsFiled) -> CashFlowStatement {
    let z = |v: Option<f64>| v.unwrap_or(0.0);
    CashFlowStatement {
        date: c.date,
        p: c.p,
        net_earnings: c.net_earnings,
        investment_gains: c.investment_gains,
        depreciation_and_amortization: c.depreciation_and_amortization,
        discount_accretion_on_investments: z(c.discount_accretion),
        equity_method_investment_impairment_losses: z(c.equity_method_impairments),
        other_adjustments: c.other_operating,
        change_in_unpaid_losses_and_loss_adjustment_expenses: c.unpaid_losses,
        change_in_deferred_charges_retroactive_reinsurance: c.deferred_charges_reinsurance,
        change_in_unearned_insurance_premiums: c.unearned_premiums,
        change_in_receivables_and_originated_loans: c.receivables_and_originated_loans,
        change_in_other_assets: c.other_assets,
        change_in_other_liabilities: c.other_liabilities,
        change_in_income_taxes: c.income_taxes,
        change_in_inventories: z(c.inventories),
        purchases_of_equity_securities: c.purchases_of_equity_securities,
        sales_of_equity_securities: c.sales_of_equity_securities,
        purchases_of_treasury_bills_and_fixed_maturity_securities: c.purchases_of_treasury_bills_and_fixed_maturities,
        sales_of_treasury_bills_and_fixed_maturity_securities: c.sales_of_treasury_bills_and_fixed_maturities,
        redemptions_and_maturities_of_treasury_bills_and_fixed_maturity_securities: c.redemptions_of_treasury_bills_and_fixed_maturities,
        acquisitions_of_businesses_net_of_cash_acquired: z(c.acquisitions_of_businesses),
        purchases_of_property_plant_and_equipment_and_equipment_held_for_lease: c.capital_expenditures,
        other_investing: c.other_investing,
        purchases_of_loans_and_finance_receivables: z(c.purchases_of_loans),
        collections_of_loans_and_finance_receivables: z(c.collections_of_loans),
        insurance_and_other_proceeds_from_borrowings: z(c.insurance_and_other_borrowings),
        insurance_and_other_repayments_of_borrowings: c.insurance_and_other_repayments,
        railroad_utilities_and_energy_proceeds_from_borrowings: z(c.railroad_utilities_and_energy_borrowings),
        railroad_utilities_and_energy_repayments_of_borrowings: c.railroad_utilities_and_energy_repayments,
        changes_in_short_term_borrowings_net: c.short_term_borrowings,
        acquisitions_of_treasury_stock: z(c.treasury_stock),
        other_financing: c.other_financing,
        effects_of_foreign_currency_exchange_rate_changes: c.effect_of_exchange_rate_changes,
    }
}

/// Every filing's balance sheet, composed, oldest first: its two tables
/// joined by day.
pub fn balance_sheets() -> Vec<BalanceSheet> {
    let liabilities = filed::liabilities_and_equity();
    filed::assets().iter().filter_map(|a| liabilities.iter().find(|l| l.date == a.date).map(|l| balance_sheet(a, l))).collect()
}

/// Every filing's statement of earnings, composed, oldest first.
pub fn income_statements() -> Vec<IncomeStatement> {
    filed::income_statements().iter().map(income_statement).collect()
}

/// Every filing's cash flows, composed, oldest first.
pub fn cash_flow_statements() -> Vec<CashFlowStatement> {
    filed::cash_flow_statements().iter().map(cash_flow_statement).collect()
}

impl Breakdown for BalanceSheet {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    /// Its assets by kind and its float by kind. What it holds: Treasury
    /// Bills and cash, the stocks and bonds and stakes its float buys, the
    /// loans its finance businesses make, its operating businesses (the
    /// manufacturers', service and retail companies' assets), its railroad,
    /// utilities and energy. Its float: what its insurers owe their
    /// policyholders and hold meanwhile, less the deferred charges its
    /// retroactive reinsurance has prepaid on it.
    fn lines(&self) -> Vec<Line> {
        let i = &self.insurance_and_other;
        let r = &self.railroad_utilities_and_energy;
        let asset = |name, v| Line::new(Measure::Assets, Axis::Kind, name, v);
        let float = |name, v| Line::new(Measure::Float, Axis::Kind, name, v);
        vec![
            asset("Treasury Bills and cash", i.short_term_investments_in_treasury_bills + i.cash_and_cash_equivalents),
            asset("Equity securities", i.investments_in_equity_securities),
            asset("Equity method investments", i.equity_method_investments),
            asset("Fixed maturity securities", i.investments_in_fixed_maturity_securities),
            asset("Loans and finance receivables", i.loans_and_finance_receivables),
            asset("Operating businesses", i.other_receivables + i.inventories + i.property_plant_and_equipment + i.equipment_held_for_lease
                + i.goodwill + i.other_intangible_assets + i.deferred_charges_retroactive_reinsurance + i.other_assets),
            asset("Railroad, utilities and energy", r.total_assets()),
            float("Unpaid losses", i.unpaid_losses_and_loss_adjustment_expenses),
            float("Unpaid losses, retroactive reinsurance", i.unpaid_losses_and_loss_adjustment_expenses_retroactive_reinsurance),
            float("Unearned premiums", i.unearned_insurance_premiums),
            float("Life, annuity and health benefits", i.life_annuity_and_health_insurance_benefits),
            float("Other policyholder liabilities", i.other_insurance_policyholder_liabilities),
            float("Less deferred charges, retroactive reinsurance", -i.deferred_charges_retroactive_reinsurance),
        ]
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        use crate::BalanceSheet as _;
        match (measure, axis) {
            (Measure::Assets, Axis::Kind) => Some(crate::BalanceSheet::total_assets(self)),
            (Measure::Float, Axis::Kind) => Some(self.insurance_and_other.float()),
            _ => None,
        }
    }
}

/// Its assets and its float by kind, each quarter's end.
pub fn series() -> Vec<crate::breakdown::Series> {
    crate::breakdown::series(&balance_sheets())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BalanceSheet as _, CashFlowStatement as _, IncomeStatement as _};

    fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1.5e6 }

    /// Each filing's balance sheet, composed, gives the totals it prints:
    /// each segment's assets and liabilities, all its assets, its
    /// liabilities, its equity, and they balance.
    #[test]
    fn each_balance_sheet_is_its_totals() {
        let (assets, liabilities) = (filed::assets(), filed::liabilities_and_equity());
        assert!(assets.len() >= 32 && liabilities.len() >= 32, "{} {}", assets.len(), liabilities.len());
        let sheets = balance_sheets();
        assert_eq!(sheets.len(), assets.len());
        for (a, b) in assets.iter().zip(&sheets) {
            let l = liabilities.iter().find(|l| l.date == a.date).unwrap();
            let d = a.date;
            assert!(near(b.insurance_and_other.total_assets(), a.insurance_and_other), "{d}: insurance and other's assets {} against {}", b.insurance_and_other.total_assets(), a.insurance_and_other);
            assert!(near(b.railroad_utilities_and_energy.total_assets(), a.railroad_utilities_and_energy), "{d}: railroad's assets");
            assert!(near(b.total_assets(), a.total_assets), "{d}: assets {} against {}", b.total_assets(), a.total_assets);
            assert!(near(b.insurance_and_other.total_liabilities(), l.insurance_and_other), "{d}: insurance and other's liabilities {} against {}", b.insurance_and_other.total_liabilities(), l.insurance_and_other);
            assert!(near(b.railroad_utilities_and_energy.total_liabilities(), l.railroad_utilities_and_energy), "{d}: railroad's liabilities");
            assert!(near(b.total_liabilities(), l.total_liabilities), "{d}: liabilities {} against {}", b.total_liabilities(), l.total_liabilities);
            assert!(near(b.berkshire_shareholders_equity(), l.shareholders_equity), "{d}: its shareholders' equity");
            assert!(near(b.total_shareholders_equity(), l.total_shareholders_equity), "{d}: equity");
            assert!(near(a.total_assets, l.total_liabilities_and_equity), "{d}: assets {} against liabilities and equity {}", a.total_assets, l.total_liabilities_and_equity);
            assert!(b.imbalance().abs() < 1.5e6, "{d}: imbalance {}", b.imbalance());
        }
    }

    /// Each filing's statement of earnings, composed, gives the totals it
    /// prints: each segment's revenues and costs, all of them, earnings
    /// before taxes, net earnings, and its shareholders'. 2020's goodwill
    /// and intangible impairments (Precision Castparts') it printed among
    /// Insurance and Other's costs; composed, they stand apart.
    #[test]
    fn each_income_statement_is_its_totals() {
        let all = filed::income_statements();
        assert!(all.len() >= 32, "{}", all.len());
        for f in all {
            let s = income_statement(f);
            let d = f.date;
            let impairments = s.goodwill_and_intangible_impairments;
            assert!(near(s.insurance_and_other.total_revenues(), f.insurance_and_other_revenues), "{d}: insurance and other's revenues");
            assert!(near(s.railroad_utilities_and_energy.total_revenues(), f.railroad_utilities_and_energy_revenues), "{d}: railroad's revenues");
            assert!(near(s.total_revenues(), f.total_revenues), "{d}: revenues");
            assert!(near(s.insurance_and_other.total_costs_and_expenses() + impairments, f.insurance_and_other_costs), "{d}: insurance and other's costs {} against {}", s.insurance_and_other.total_costs_and_expenses(), f.insurance_and_other_costs);
            assert!(near(s.railroad_utilities_and_energy.total_costs_and_expenses(), f.railroad_utilities_and_energy_costs), "{d}: railroad's costs");
            assert!(near(s.total_costs_and_expenses() + impairments, f.total_costs_and_expenses), "{d}: costs");
            assert!(near(s.income_before_income_tax(), f.earnings_before_income_taxes), "{d}: before taxes {} against {}", s.income_before_income_tax(), f.earnings_before_income_taxes);
            assert!(near(s.net_income(), f.net_earnings), "{d}: net earnings");
            assert!(near(s.net_earnings_attributable_to_berkshire(), f.net_earnings_attributable_to_shareholders), "{d}: its shareholders'");
        }
    }

    /// Each filing's cash flows, composed, give the totals it prints: each
    /// section's, the change, and the cash at the period's end.
    #[test]
    fn each_cash_flow_statement_is_its_totals() {
        let all = filed::cash_flow_statements();
        assert!(all.len() >= 32, "{}", all.len());
        for f in all {
            let c = cash_flow_statement(f);
            let d = f.date;
            assert!(near(c.net_cash_from_operating_activities(), f.net_cash_from_operating_activities), "{d}: operating {} against {}", c.net_cash_from_operating_activities(), f.net_cash_from_operating_activities);
            assert!(near(c.net_cash_from_investing_activities(), f.net_cash_from_investing_activities), "{d}: investing {} against {}", c.net_cash_from_investing_activities(), f.net_cash_from_investing_activities);
            assert!(near(c.net_cash_from_financing_activities(), f.net_cash_from_financing_activities), "{d}: financing {} against {}", c.net_cash_from_financing_activities(), f.net_cash_from_financing_activities);
            assert!(near(c.change_in_cash(), f.net_change_in_cash), "{d}: change {} against {}", c.change_in_cash(), f.net_change_in_cash);
            assert!(near(f.cash_at_beginning + f.net_change_in_cash, f.cash_at_end), "{d}: cash");
        }
    }

    /// Its charts: assets by kind and float by kind, every quarter's end;
    /// the float, its insurers' (its total as the module's float()).
    #[test]
    fn its_panels() {
        let panels = crate::breakdown::panels(&series());
        let titles: Vec<String> = panels.iter().map(|p| p.title()).collect();
        assert_eq!(titles, ["assets by kind, each quarter", "float by kind, each quarter"]);
        assert!(crate::breakdown::gaps(&balance_sheets(), 1.5e6).is_empty());
    }
}

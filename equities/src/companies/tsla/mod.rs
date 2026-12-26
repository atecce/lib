use crate::Ticker;
use crate::Period;
use crate::Statement;
use crate::BalanceSheet as BS;
use crate::IncomeStatement as IS;
use crate::ClassifiedBalanceSheet as CBS;
use crate::OperatingIncomeStatement as OIS;
use crate::MultiStepIncomeStatement as MIS;
use crate::CashFlowStatement as CFS;

use chrono::NaiveDate;

/// Every 10-Q's and 10-K's statements as filed, synthesized from the
/// filings' text (perl/literals.pl and this module's specs).
pub mod filed;
/// Each filing's earnings per share and the shares behind them
/// (earnings_per_share.spec): generated.
pub mod earnings_per_share;
/// What comes due year by year: debt principal (debt_maturities.spec),
/// operating and finance lease payments (operating_lease_maturities.spec,
/// finance_lease_maturities.spec): generated.
pub mod maturities;
/// Each filing's provision for income taxes and effective rate
/// (effective_tax_rate.spec): generated.
pub mod effective_tax_rate;
/// Long-lived assets by region (long_lived_assets.rs; its literals
/// generated, filed_long_lived_assets.rs).
pub mod long_lived_assets;
pub mod filed_long_lived_assets;
pub use long_lived_assets::LongLivedAssetsByRegion;
/// Its net investment in sales-type leases, each balance sheet day
/// (lease_receivables.rs; filed_lease_receivables.rs, generated from
/// lease_receivables.spec).
pub mod lease_receivables;
pub mod filed_lease_receivables;
pub use lease_receivables::LeaseReceivables;

/// Each filing's inventories by stage (inventories.spec).
pub mod inventories;
/// Each filing's product warranty roll-forward (warranty.spec).
pub mod warranty;

/// Property, plant and equipment by category (property.rs), each filing's
/// as filed (filed_property.rs, from property.spec).
pub mod property;
pub mod filed_property;
/// Each filing's stock-based compensation by function (stock_compensation.spec).
pub mod stock_compensation;

/// Revenues by source and by region, and the segments' results, each
/// filing's, typed (crate::breakdown::Breakdown).
pub mod breakdowns;
pub use breakdowns::{RevenuesByRegion, RevenuesBySource, SegmentResults, VehiclesByModel};

/// Each filing's breakdowns as filed, synthesized from the filings' text
/// (perl/literals.pl and this module's breakdown specs).
pub mod filed_breakdowns;
/// Its vehicles by model, from its results 8-Ks (production.spec,
/// deliveries.spec, and their update letters'). Generated.
pub mod filed_vehicles;
/// Its vehicles by model before the releases tabled them, from their prose
/// (perl/vehicles_in_prose.pl, lib's parse). Generated.
pub mod filed_vehicles_in_prose;

/// Its revenue each quarter by product (its sources) and by region, and
/// each segment's revenue and gross margin (%) (breakdowns.rs), as charts
/// name them ("revenue:product=Automotive sales", "margin:segment=Energy
/// generation and storage"): the library's own, for any device.
pub fn breakdowns() -> Vec<(String, Vec<(NaiveDate, f64)>)> {
    breakdowns::breakdowns()
}

/// Every filed statement's items (filed.rs: each 10-Q's and 10-K's, as
/// filed), oldest first: the company's figures from the library itself,
/// which a device reads before any store or network
/// (crate::local::with_filed).
pub fn filed_reported() -> Vec<crate::item::Reported> {
    filed::balance_sheets().iter().flat_map(|s| s.reported())
        .chain(filed::income_statements().iter().flat_map(|s| s.reported()))
        .chain(filed::cash_flow_statements().iter().flat_map(|s| s.reported()))
        .collect()
}

/// The stock's splits: the day each took effect and its ratio (public
/// record; the closes' adjustment for them is undone by these).
pub const SPLITS: &[(NaiveDate, f64)] = &[(NaiveDate::from_ymd_opt(2020, 8, 31).unwrap(), 5.0), (NaiveDate::from_ymd_opt(2022, 8, 25).unwrap(), 3.0)];

/// The stock's daily closes as traded, oldest first (days since 1970):
/// the compiled closes (crate::prices) with their adjustment for splits undone.
/// Empty where the binary has no closes.
pub fn actual_closes() -> Vec<(i32, f64)> {
    if let Some(t) = crate::prices::traded("TSLA") { return t.iter().map(|r| (r.day, r.close)).collect() }
    let dividends = [];
    crate::prices::actual(&crate::prices::closes("TSLA"), SPLITS, &dividends)
}

/// Who this company is with each regulator it files with (company.rs
/// dispatches its own elements, names and corrections by these).
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1318605)];
/// It makes and sells cars and energy storage.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

pub struct BalanceSheet {
    pub date: NaiveDate,

    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: Option<f64>,
    pub accounts_receivable_net: f64,
    pub inventories: f64,
    pub prepaid_expenses_and_other_current_assets: f64,

    pub operating_lease_vehicles_net: Option<f64>,
    pub solar_energy_systems_net: Option<f64>,

    pub property_and_equipment_net: f64,
    pub operating_lease_assets: Option<f64>,
    pub digital_assets: Option<f64>,
    pub intangible_assets_net: Option<f64>,
    pub goodwill: Option<f64>,
    pub deferred_income_tax_assets: Option<f64>,
    pub other_assets: f64,

    pub accounts_payable: f64,
    pub accrued_and_other_current_liabilities: f64,
    pub deferred_revenue: f64,
    pub customer_deposits: Option<f64>,
    pub current_portion_of_debt_and_finance_leases: f64,

    pub debt_and_finance_leases_net_of_current_portion: f64,
    pub deferred_revenue_net_of_current_portion: f64,
    pub other_long_term_liabilities: f64,

    pub stockholders_equity: f64,

    // Lines a filing shows apart, or folds into another (None): restricted
    // cash, MyPower notes and resale value guarantees stood alone through
    // the 2019 10-K; from 2020 they're in prepaid expenses, other assets,
    // accrued liabilities and other long-term liabilities, and the 2020
    // filings restate 2019's year-end so. A sheet says what its filing
    // said; the folded_* methods give the later presentation for any.
    pub restricted_cash: Option<f64>,
    pub mypower_customer_notes_receivable_net_of_current_portion: Option<f64>,
    pub restricted_cash_net_of_current_portion: Option<f64>,
    pub resale_value_guarantees: Option<f64>,
    pub resale_value_guarantees_net_of_current_portion: Option<f64>,

    // Lines of some years only (None in the others). Liabilities: the
    // warrants' liability (the convertible preferred's in 2010, the common's
    // to 2013, us-gaap's DerivativeLiabilitiesNoncurrent), SolarCity's
    // solar bonds and notes to related parties (2016-2018,
    // NotesPayableRelatedParties*).
    pub warrant_liability: Option<f64>,
    pub current_portion_of_solar_bonds_and_notes_to_related_parties: Option<f64>,
    pub solar_bonds_to_related_parties_net_of_current_portion: Option<f64>,
    pub convertible_senior_notes_to_related_parties: Option<f64>,
    // Between liabilities and equity (temporary equity): convertible notes
    // redeemable for cash (2013-2019, TemporaryEquityCarryingAmount...),
    // the redeemable noncontrolling interests (2016 on,
    // RedeemableNoncontrollingInterestEquityCarryingAmount), and before
    // the IPO the convertible preferred stock (2010,
    // TemporaryEquityCarryingAmountAttributableToParent).
    pub convertible_senior_notes_in_temporary_equity: Option<f64>,
    pub redeemable_noncontrolling_interests: Option<f64>,
    pub convertible_preferred_stock: Option<f64>,
    // In equity, beside the stockholders' (2016 on, MinorityInterest).
    pub noncontrolling_interests: Option<f64>,
}

impl BalanceSheet {
    /// Prepaid expenses and other current assets, restricted cash in them.
    pub fn folded_prepaid_expenses_and_other_current_assets(&self) -> f64 {
        self.prepaid_expenses_and_other_current_assets + self.restricted_cash.unwrap_or(0.0)
    }
    /// Other assets, MyPower notes and long-term restricted cash in them.
    pub fn folded_other_assets(&self) -> f64 {
        self.other_assets + self.mypower_customer_notes_receivable_net_of_current_portion.unwrap_or(0.0)
            + self.restricted_cash_net_of_current_portion.unwrap_or(0.0)
    }
    /// Accrued liabilities and other, resale value guarantees in them.
    pub fn folded_accrued_and_other_current_liabilities(&self) -> f64 {
        self.accrued_and_other_current_liabilities + self.resale_value_guarantees.unwrap_or(0.0)
    }
    /// Other long-term liabilities, long-term resale value guarantees in them.
    pub fn folded_other_long_term_liabilities(&self) -> f64 {
        self.other_long_term_liabilities + self.resale_value_guarantees_net_of_current_portion.unwrap_or(0.0)
    }
    /// What's between liabilities and equity: convertible notes redeemable
    /// for cash, redeemable noncontrolling interests.
    pub fn temporary_equity(&self) -> f64 {
        self.convertible_senior_notes_in_temporary_equity.unwrap_or(0.0)
            + self.redeemable_noncontrolling_interests.unwrap_or(0.0)
            + self.convertible_preferred_stock.unwrap_or(0.0)
    }
    /// The company's own securities between liabilities and equity (its
    /// convertible notes redeemable for cash, its convertible preferred
    /// before its IPO), where the sheet has any.
    pub fn temporary_equity_attributable_to_parent(&self) -> Option<f64> {
        match (self.convertible_senior_notes_in_temporary_equity, self.convertible_preferred_stock) {
            (None, None) => None,
            (n, p) => Some(n.unwrap_or(0.0) + p.unwrap_or(0.0)),
        }
    }
    /// The sheet's other side, as its last line: liabilities, temporary
    /// equity, the stockholders' equity and the noncontrolling interests.
    pub fn total_liabilities_and_equity(&self) -> f64 {
        BS::total_liabilities(self) + self.temporary_equity() + self.stockholders_equity + self.noncontrolling_interests.unwrap_or(0.0)
    }
}

impl Statement for BalanceSheet {
    fn ticker(&self) -> Ticker {
        Ticker::new("TSLA")
    }
    fn period(&self) -> Period {
        Period::PointInTime
    }
}

impl BS for BalanceSheet {
    fn total_assets(&self) -> f64 {
        self.total_current_assets()
            + self.operating_lease_vehicles_net.unwrap_or(0.0)
            + self.solar_energy_systems_net.unwrap_or(0.0)
            + self.property_and_equipment_net
            + self.operating_lease_assets.unwrap_or(0.0)
            + self.digital_assets.unwrap_or(0.0)
            + self.intangible_assets_net.unwrap_or(0.0)
            + self.goodwill.unwrap_or(0.0)
            + self.deferred_income_tax_assets.unwrap_or(0.0)
            + self.folded_other_assets()
    }
    fn total_liabilities(&self) -> f64 {
        self.total_current_liabilities()
            + self.debt_and_finance_leases_net_of_current_portion
            + self.deferred_revenue_net_of_current_portion
            + self.folded_other_long_term_liabilities()
            + self.warrant_liability.unwrap_or(0.0)
            + self.solar_bonds_to_related_parties_net_of_current_portion.unwrap_or(0.0)
            + self.convertible_senior_notes_to_related_parties.unwrap_or(0.0)
    }
}

impl CBS for BalanceSheet {
    fn total_current_assets(&self) -> f64 {
        self.cash_and_cash_equivalents
            + self.marketable_securities.unwrap_or(0.0)
            + self.accounts_receivable_net
            + self.inventories
            + self.folded_prepaid_expenses_and_other_current_assets()
    }
    fn total_current_liabilities(&self) -> f64 {
        self.accounts_payable
            + self.folded_accrued_and_other_current_liabilities()
            + self.deferred_revenue
            + self.customer_deposits.unwrap_or(0.0)
            + self.current_portion_of_debt_and_finance_leases
            + self.current_portion_of_solar_bonds_and_notes_to_related_parties.unwrap_or(0.0)
    }
}

pub struct IncomeStatement {
    pub date: NaiveDate,
    pub period: Period,

    pub automotive_sales_revenue: f64,
    pub automotive_regulatory_credits: Option<f64>,
    pub automotive_leasing_revenue: Option<f64>,

    pub energy_generation_and_storage_revenue: Option<f64>,
    pub services_and_other_revenue: Option<f64>,

    pub automotive_sales_cost_of_revenue: f64,
    pub automotive_leasing_cost_of_revenue: Option<f64>,

    pub energy_generation_and_storage_cost_of_revenue: Option<f64>,
    pub services_and_other_cost_of_revenue: Option<f64>,

    pub research_and_development: f64,
    pub selling_general_and_administrative: f64,
    pub restructuring_and_other: Option<f64>,

    pub interest_income: f64,
    pub interest_expense: f64,
    pub other_expense_income_net: f64,

    pub provision_for_income_taxes: Option<f64>,
    /// Net income of minority holders in subsidiaries (and redeemable
    /// ones), which the parent's net income excludes.
    pub net_income_attributable_to_noncontrolling_interests: Option<f64>,

    /// Development services, 2010-2014: the powertrains and battery packs
    /// Tesla developed for Daimler and Toyota, their revenue and its cost
    /// (None after).
    pub development_services_revenue: Option<f64>,
    pub development_services_cost_of_revenue: Option<f64>,
}

impl Statement for IncomeStatement {
    fn ticker(&self) -> Ticker {
        Ticker::new("TSLA")
    }
    fn period(&self) -> Period {
        self.period
    }
}

impl IS for IncomeStatement {
    fn income_before_income_tax(&self) -> f64 {
        self.operating_income()
            + self.interest_income
            + self.interest_expense
            + self.other_expense_income_net
    }
    fn net_income(&self) -> f64 {
        self.income_before_income_tax() - self.provision_for_income_taxes.unwrap_or(0.0)
    }
}

impl IncomeStatement {
    /// The parent's: net income less the minority holders' share.
    pub fn net_income_attributable_to_common_stockholders(&self) -> f64 {
        IS::net_income(self) - self.net_income_attributable_to_noncontrolling_interests.unwrap_or(0.0)
    }
}

impl OIS for IncomeStatement {
    /// Tesla's "Income from operations": gross profit less operating expenses.
    fn operating_income(&self) -> f64 {
        self.gross_profit() - self.total_operating_expenses()
    }
}

impl MIS for IncomeStatement {
    fn gross_profit(&self) -> f64 {
        self.total_revenues() - self.total_cost_of_revenues()
    }
    fn total_operating_expenses(&self) -> f64 {
        self.research_and_development
            + self.selling_general_and_administrative
            + self.restructuring_and_other.unwrap_or(0.0)
    }
}

impl IncomeStatement {
    pub fn total_automotive_revenues(&self) -> f64 {
        self.automotive_sales_revenue
            + self.automotive_regulatory_credits.unwrap_or(0.0)
            + self.automotive_leasing_revenue.unwrap_or(0.0)
    }
    pub fn total_revenues(&self) -> f64 {
        self.total_automotive_revenues()
            + self.energy_generation_and_storage_revenue.unwrap_or(0.0)
            + self.services_and_other_revenue.unwrap_or(0.0)
            + self.development_services_revenue.unwrap_or(0.0)
    }
    pub fn total_automotive_cost_of_revenues(&self) -> f64 {
        self.automotive_sales_cost_of_revenue
            + self.automotive_leasing_cost_of_revenue.unwrap_or(0.0)
    }
    pub fn total_cost_of_revenues(&self) -> f64 {
        self.total_automotive_cost_of_revenues()
            + self.energy_generation_and_storage_cost_of_revenue.unwrap_or(0.0)
            + self.services_and_other_cost_of_revenue.unwrap_or(0.0)
            + self.development_services_cost_of_revenue.unwrap_or(0.0)
    }
}

pub struct CashFlowStatement {
    pub date: NaiveDate,
    pub period: Period,

    pub net_income: f64,

    pub depreciation_amortization_and_impairment: f64,
    pub stock_based_compensation: f64,
    pub inventory_and_purchase_commitments_write_downs: f64,
    pub foreign_currency_transaction_net_unrealized_loss: Option<f64>,
    pub deferred_income_taxes: Option<f64>,
    pub non_cash_interest_and_other_operating_activities: Option<f64>,
    pub digital_assets_gain_net: Option<f64>,

    pub changes_in_accounts_receivable: f64,
    pub changes_in_inventory: f64,
    pub changes_in_operating_lease_vehicles: Option<f64>,
    pub changes_in_prepaid_expenses_and_other_assets: f64,
    pub changes_in_accounts_payable_accrued_and_other_liabilities: f64,
    pub changes_in_deferred_revenue: f64,

    pub purchases_of_property_and_equipment_excluding_finance_leases_net_of_sales: f64,
    pub purchases_of_investments: Option<f64>,
    pub proceeds_from_maturities_of_investments: Option<f64>,
    pub proceeds_from_sales_of_investments: Option<f64>,

    pub proceeds_from_issuances_of_debt: Option<f64>,
    pub repayments_of_debt: Option<f64>,
    pub proceeds_from_exercises_of_stock_options_and_other_stock_issuances: f64,
    pub principal_payments_on_finance_leases: f64,
    pub proceeds_received_from_directors_in_shareholder_settlement: Option<f64>,
    pub payment_of_legal_fees_associated_with_shareholder_settlement: Option<f64>,
    pub debt_issuance_costs: Option<f64>,
    pub distributions_paid_to_noncontrolling_interests_in_subsidiaries: Option<f64>,
    pub payments_for_buy_outs_of_noncontrolling_interests_in_subsidiaries: Option<f64>,

    pub effect_of_exchange_rate_changes_on_cash_and_cash_equivalents_and_restricted_cash: Option<f64>,

    pub cash_and_cash_equivalents_and_restricted_cash_beginning_of_period: f64,

    pub acquisitions_of_property_and_equipment_included_in_liabilities: Option<f64>,
    pub leased_assets_obtained_in_exchange_for_finance_lease_liabilities: Option<f64>,
    pub leased_assets_obtained_in_exchange_for_operating_lease_liabilities: Option<f64>,
    /// Cash at the period's end as the statement prints it: what its lines
    /// add to (cash_and_cash_equivalents_and_restricted_cash_end_of_period),
    /// held to it in a test.
    pub filed_cash_end_of_period: f64,

    // Lines of some years only, each in its section (None in the others).
    // Operating: the warrants' fair value (2010-2013); the amortization of
    // debt discounts and issuance costs (2013-2020); fixed assets' losses
    // on disposal; the lesser non-cash lines of a year (2010's deferred
    // development compensation, the DOE loan costs written off, the loss
    // on acquiring SolarCity, a discounted convertible's repaid interest);
    // the SpaceX stake's unrealized gain (2026); and the changes in
    // customer deposits (once "reservation payments"), resale value
    // guarantees and other long-term liabilities.
    pub change_in_fair_value_of_warrant_liabilities: Option<f64>,
    pub amortization_of_debt_discounts_and_issuance_costs: Option<f64>,
    pub loss_on_disposals_of_fixed_assets: Option<f64>,
    pub other_non_cash_operating_activities: Option<f64>,
    pub spacex_equity_investment_unrealized_gain: Option<f64>,
    pub changes_in_customer_deposits: Option<f64>,
    pub changes_in_resale_value_guarantees: Option<f64>,
    pub changes_in_other_long_term_liabilities: Option<f64>,
    // Investing: solar energy systems bought (2017-2024); business
    // combinations, net of their cash; intangible assets; government
    // grants received; digital assets bought and sold (2021-2022); the
    // SpaceX stake (2026); the restricted cash and the DOE loan's
    // dedicated accounts (2010-2017); the Fremont factory (2010).
    pub purchases_of_solar_energy_systems: Option<f64>,
    pub business_combinations_net_of_cash_acquired: Option<f64>,
    pub purchases_of_intangible_assets: Option<f64>,
    pub receipt_of_government_grants: Option<f64>,
    pub purchases_of_digital_assets: Option<f64>,
    pub proceeds_from_sales_of_digital_assets: Option<f64>,
    pub purchase_of_spacex_equity_investment: Option<f64>,
    pub changes_in_restricted_cash_and_doe_accounts: Option<f64>,
    pub payments_for_fremont_factory: Option<f64>,
    // Financing: common stock sold in offerings and placements; the
    // collateralized lease borrowings (2014-2021); warrants sold and
    // settled, convertible note hedges bought and settled (2013-2019);
    // noncontrolling interests' investments (2016-2021); stock
    // compensation's excess tax benefits (2010).
    pub proceeds_from_issuances_of_common_stock: Option<f64>,
    pub collateralized_lease_borrowings: Option<f64>,
    pub proceeds_from_issuances_of_warrants: Option<f64>,
    pub payments_for_settlements_of_warrants: Option<f64>,
    pub purchases_of_convertible_note_hedges: Option<f64>,
    pub proceeds_from_settlements_of_convertible_note_hedges: Option<f64>,
    pub proceeds_from_investments_by_noncontrolling_interests: Option<f64>,
    pub excess_tax_benefits_from_stock_based_compensation: Option<f64>,
}

/// The sum of a statement's lines of some years only.
fn some(lines: &[Option<f64>]) -> f64 {
    lines.iter().map(|v| v.unwrap_or(0.0)).sum()
}

impl Statement for CashFlowStatement {
    fn ticker(&self) -> Ticker {
        Ticker::new("TSLA")
    }
    fn period(&self) -> Period {
        self.period
    }
}

impl CashFlowStatement {
    fn net_cash_provided_by_operating_activities(&self) -> f64 {
        self.net_income
            + self.depreciation_amortization_and_impairment
            + self.stock_based_compensation
            + self.inventory_and_purchase_commitments_write_downs
            + self.foreign_currency_transaction_net_unrealized_loss.unwrap_or(0.0)
            + self.deferred_income_taxes.unwrap_or(0.0)
            + self.non_cash_interest_and_other_operating_activities.unwrap_or(0.0)
            + self.digital_assets_gain_net.unwrap_or(0.0)
            + self.changes_in_accounts_receivable
            + self.changes_in_inventory
            + self.changes_in_operating_lease_vehicles.unwrap_or(0.0)
            + self.changes_in_prepaid_expenses_and_other_assets
            + self.changes_in_accounts_payable_accrued_and_other_liabilities
            + self.changes_in_deferred_revenue
            + some(&[
                self.change_in_fair_value_of_warrant_liabilities,
                self.amortization_of_debt_discounts_and_issuance_costs,
                self.loss_on_disposals_of_fixed_assets,
                self.other_non_cash_operating_activities,
                self.spacex_equity_investment_unrealized_gain,
                self.changes_in_customer_deposits,
                self.changes_in_resale_value_guarantees,
                self.changes_in_other_long_term_liabilities,
            ])
    }
    fn net_cash_used_in_investing_activities(&self) -> f64 {
        self.purchases_of_property_and_equipment_excluding_finance_leases_net_of_sales
            + self.purchases_of_investments.unwrap_or(0.0)
            + self.proceeds_from_maturities_of_investments.unwrap_or(0.0)
            + self.proceeds_from_sales_of_investments.unwrap_or(0.0)
            + some(&[
                self.purchases_of_solar_energy_systems,
                self.business_combinations_net_of_cash_acquired,
                self.purchases_of_intangible_assets,
                self.receipt_of_government_grants,
                self.purchases_of_digital_assets,
                self.proceeds_from_sales_of_digital_assets,
                self.purchase_of_spacex_equity_investment,
                self.changes_in_restricted_cash_and_doe_accounts,
                self.payments_for_fremont_factory,
            ])
    }
    fn net_cash_provided_by_financing_activities(&self) -> f64 {
        self.proceeds_from_issuances_of_debt.unwrap_or(0.0)
            + self.repayments_of_debt.unwrap_or(0.0)
            + self.proceeds_from_exercises_of_stock_options_and_other_stock_issuances
            + self.principal_payments_on_finance_leases
            + self.proceeds_received_from_directors_in_shareholder_settlement.unwrap_or(0.0)
            + self.payment_of_legal_fees_associated_with_shareholder_settlement.unwrap_or(0.0)
            + self.debt_issuance_costs.unwrap_or(0.0)
            + self.distributions_paid_to_noncontrolling_interests_in_subsidiaries.unwrap_or(0.0)
            + self.payments_for_buy_outs_of_noncontrolling_interests_in_subsidiaries.unwrap_or(0.0)
            + some(&[
                self.proceeds_from_issuances_of_common_stock,
                self.collateralized_lease_borrowings,
                self.proceeds_from_issuances_of_warrants,
                self.payments_for_settlements_of_warrants,
                self.purchases_of_convertible_note_hedges,
                self.proceeds_from_settlements_of_convertible_note_hedges,
                self.proceeds_from_investments_by_noncontrolling_interests,
                self.excess_tax_benefits_from_stock_based_compensation,
            ])
    }
    fn net_increase_in_cash_and_cash_equivalents_and_restricted_cash(&self) -> f64 {
        self.net_cash_provided_by_operating_activities()
            + self.net_cash_used_in_investing_activities()
            + self.net_cash_provided_by_financing_activities()
            + self.effect_of_exchange_rate_changes_on_cash_and_cash_equivalents_and_restricted_cash.unwrap_or(0.0)
    }
    /// Cash at the period's end, as the statement's lines add to it.
    pub fn cash_and_cash_equivalents_and_restricted_cash_end_of_period(&self) -> f64 {
        self.net_increase_in_cash_and_cash_equivalents_and_restricted_cash()
            + self.cash_and_cash_equivalents_and_restricted_cash_beginning_of_period
    }
}

pub const Q4_2019_BALANCE_SHEET: BalanceSheet = BalanceSheet {
    date: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(),

    cash_and_cash_equivalents: 6_268_000_000.0,
    marketable_securities: None,
    accounts_receivable_net: 1_324_000_000.0,
    inventories: 3_552_000_000.0,
    prepaid_expenses_and_other_current_assets: 959_000_000.0,

    operating_lease_vehicles_net: Some(2_447_000_000.0),
    solar_energy_systems_net: Some(6_138_000_000.0),

    property_and_equipment_net: 10_396_000_000.0,
    operating_lease_assets: Some(1_218_000_000.0),
    digital_assets: None,
    intangible_assets_net: Some(339_000_000.0),
    goodwill: Some(198_000_000.0),
    deferred_income_tax_assets: None,
    other_assets: 1_470_000_000.0,

    accounts_payable: 3_771_000_000.0,
    accrued_and_other_current_liabilities: 3_222_000_000.0,
    deferred_revenue: 1_163_000_000.0,
    customer_deposits: Some(726_000_000.0),
    current_portion_of_debt_and_finance_leases: 1_785_000_000.0,

    debt_and_finance_leases_net_of_current_portion: 11_634_000_000.0,
    deferred_revenue_net_of_current_portion: 1_207_000_000.0,
    other_long_term_liabilities: 2_691_000_000.0,

    stockholders_equity: 6_618_000_000.0,

    restricted_cash: None,
    mypower_customer_notes_receivable_net_of_current_portion: None,
    restricted_cash_net_of_current_portion: None,
    resale_value_guarantees: None,
    resale_value_guarantees_net_of_current_portion: None,
    warrant_liability: None,
    current_portion_of_solar_bonds_and_notes_to_related_parties: None,
    solar_bonds_to_related_parties_net_of_current_portion: None,
    convertible_senior_notes_to_related_parties: None,
    convertible_senior_notes_in_temporary_equity: None,
    redeemable_noncontrolling_interests: None,
    convertible_preferred_stock: None,
    noncontrolling_interests: None,
};

/// 2019's year-end as Tesla's 2019 10-K filed it, the lines it showed
/// apart as Some; generated from the filing's text by perl/statement.pl
/// (companies/tsla/balance_sheet.spec). Q4_2019_BALANCE_SHEET is the same
/// day as the 2020 10-Qs restate it, those lines folded in.
pub const Q4_2019_BALANCE_SHEET_AS_FILED: BalanceSheet = BalanceSheet {
    date: chrono::NaiveDate::from_ymd_opt(2019, 12, 31).unwrap(),
    cash_and_cash_equivalents: 6_268_000_000.0,
    marketable_securities: None,
    accounts_receivable_net: 1_324_000_000.0,
    inventories: 3_552_000_000.0,
    prepaid_expenses_and_other_current_assets: 713_000_000.0,
    operating_lease_vehicles_net: Some(2_447_000_000.0),
    solar_energy_systems_net: Some(6_138_000_000.0),
    property_and_equipment_net: 10_396_000_000.0,
    operating_lease_assets: Some(1_218_000_000.0),
    digital_assets: None,
    intangible_assets_net: Some(339_000_000.0),
    goodwill: Some(198_000_000.0),
    deferred_income_tax_assets: None,
    other_assets: 808_000_000.0,
    accounts_payable: 3_771_000_000.0,
    accrued_and_other_current_liabilities: 2_905_000_000.0,
    deferred_revenue: 1_163_000_000.0,
    customer_deposits: Some(726_000_000.0),
    current_portion_of_debt_and_finance_leases: 1_785_000_000.0,
    debt_and_finance_leases_net_of_current_portion: 11_634_000_000.0,
    deferred_revenue_net_of_current_portion: 1_207_000_000.0,
    other_long_term_liabilities: 2_655_000_000.0,
    stockholders_equity: 6_618_000_000.0,
    restricted_cash: Some(246_000_000.0),
    mypower_customer_notes_receivable_net_of_current_portion: Some(393_000_000.0),
    restricted_cash_net_of_current_portion: Some(269_000_000.0),
    resale_value_guarantees: Some(317_000_000.0),
    resale_value_guarantees_net_of_current_portion: Some(36_000_000.0),
    warrant_liability: None,
    current_portion_of_solar_bonds_and_notes_to_related_parties: None,
    solar_bonds_to_related_parties_net_of_current_portion: None,
    convertible_senior_notes_to_related_parties: None,
    convertible_senior_notes_in_temporary_equity: None,
    redeemable_noncontrolling_interests: None,
    convertible_preferred_stock: None,
    noncontrolling_interests: None,
};

impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_cash_equivalents,
        MarketableSecurities => option marketable_securities,
        AccountsReceivableNet => field accounts_receivable_net,
        Inventories => field inventories,
        PrepaidExpensesAndOtherCurrentAssets => field prepaid_expenses_and_other_current_assets,
        TotalCurrentAssets => method total_current_assets,
        OperatingLeaseVehiclesNet => option operating_lease_vehicles_net,
        SolarEnergySystemsNet => option solar_energy_systems_net,
        PropertyAndEquipmentNet => field property_and_equipment_net,
        OperatingLeaseAssets => option operating_lease_assets,
        Goodwill => option goodwill,
        DigitalAssets => option digital_assets,
        IntangibleAssetsNet => option intangible_assets_net,
        DeferredIncomeTaxAssets => option deferred_income_tax_assets,
        OtherAssets => field other_assets,
        TotalAssets => method total_assets,
        AccountsPayable => field accounts_payable,
        AccruedAndOtherCurrentLiabilities => field accrued_and_other_current_liabilities,
        DeferredRevenue => field deferred_revenue,
        ShortTermDebt => field current_portion_of_debt_and_finance_leases,
        TotalCurrentLiabilities => method total_current_liabilities,
        DebtAndFinanceLeasesNetOfCurrentPortion => field debt_and_finance_leases_net_of_current_portion,
        DeferredRevenueNetOfCurrentPortion => field deferred_revenue_net_of_current_portion,
        OtherLongTermLiabilities => field other_long_term_liabilities,
        TotalLiabilities => method total_liabilities,
        StockholdersEquity => field stockholders_equity,
        RestrictedCashCurrent => option restricted_cash,
        RestrictedCashNoncurrent => option restricted_cash_net_of_current_portion,
        LongTermAccountsNotesAndLoansReceivableNetNoncurrent => option mypower_customer_notes_receivable_net_of_current_portion,
        MinorityInterest => option noncontrolling_interests,
        RedeemableNoncontrollingInterestEquityCarryingAmount => option redeemable_noncontrolling_interests,
        TemporaryEquityCarryingAmountAttributableToParent => optional temporary_equity_attributable_to_parent,
    ]
}

impl_reported! {
    IncomeStatement,
    [
//        AutomotiveSalesRevenue => field automotive_sales_revenue,
//        AutomotiveRegulatoryCredits => option automotive_regulatory_credits,
//        AutomotiveLeasingRevenue => option automotive_leasing_revenue,
//        EnergyGenerationAndStorageRevenue => option energy_generation_and_storage_revenue,
//        ServicesAndOtherRevenue => option services_and_other_revenue,
        Revenue => method total_revenues,
//        AutomotiveSalesCost => field automotive_sales_cost_of_revenue,
//        AutomotiveLeasingCost => option automotive_leasing_cost_of_revenue,
//        EnergyGenerationAndStorageCost => option energy_generation_and_storage_cost_of_revenue,
//        ServicesAndOtherCost => option services_and_other_cost_of_revenue,
        CostOfRevenue => method total_cost_of_revenues,
        GrossProfit => method gross_profit,
        ResearchAndDevelopment => field research_and_development,
        SalesGeneralAndAdministrative => field selling_general_and_administrative,
        RestructuringAndOther => option restructuring_and_other,
        TotalOperatingExpenses => method total_operating_expenses,
        OperatingIncome => method operating_income,
        InterestIncome => field interest_income,
        InterestExpense => field interest_expense,
        OtherIncomeNet => field other_expense_income_net,
        IncomeBeforeIncomeTax => method income_before_income_tax,
        IncomeTaxExpense => option provision_for_income_taxes,
        ProfitLoss => method net_income,
        NetIncome => method net_income_attributable_to_common_stockholders,
    ]
}

// The lines the EDGAR reader reads from a cash-flow statement, for the
// known-answer test (filings/q3_2025).
impl_reported! {
    CashFlowStatement,
    [
        DepreciationAndAmoritization => field depreciation_amortization_and_impairment,
        StockBasedCompensationExpense => field stock_based_compensation,
        ChangeInInventories => field changes_in_inventory,
        NetCashProvidedByOperatingActivities => method net_cash_provided_by_operating_activities,
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => field purchases_of_property_and_equipment_excluding_finance_leases_net_of_sales,
        NetCashUsedInInvestingActivities => method net_cash_used_in_investing_activities,
        NetCashUsedInFinancingActivities => method net_cash_provided_by_financing_activities,
        ChangeInCashAndCashEquivalents => method net_increase_in_cash_and_cash_equivalents_and_restricted_cash,
    ]
}

impl CFS for CashFlowStatement {
    fn net_cash_from_operating_activities(&self) -> f64 {
        self.net_cash_provided_by_operating_activities()
    }
    fn net_cash_from_investing_activities(&self) -> f64 {
        self.net_cash_used_in_investing_activities()
    }
    fn net_cash_from_financing_activities(&self) -> f64 {
        self.net_cash_provided_by_financing_activities()
    }
}

/// The item one of Tesla's own elements reports: its depreciation and
/// amortization, with impairment, carries its own.
pub fn item(tag: &str) -> Option<crate::item::Item> {
    match tag {
        "tsla_DepreciationAmortizationAndImpairment" => Some(crate::item::Item::DepreciationAndAmoritization),
        _ => None,
    }
}

#[cfg(test)]
mod own_element_tests {
    #[test]
    fn its_own_elements() {
        assert_eq!(super::item("tsla_DepreciationAmortizationAndImpairment"),
                   Some(crate::item::Item::DepreciationAndAmoritization));
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Where a filing's income statement and cash flows cover one period (a
    /// 10-K's year, a first quarter's three months), the income statement's
    /// net income is the cash flows' first line: the statements, read apart
    /// from the text, agree with each other.
    #[test]
    fn each_filings_statements_agree() {
        use crate::IncomeStatement as _;
        let (incomes, flows) = (filed::income_statements(), filed::cash_flow_statements());
        let mut compared = 0;
        for i in incomes {
            // The cash flows of the same filing: its date.
            let Some(c) = flows.iter().find(|c| c.date == i.date) else { continue };
            if i.period != c.period { continue }
            assert!((i.net_income() - c.net_income).abs() < 1.0, "{}: income statement {} against cash flows {}", i.date, i.net_income(), c.net_income);
            compared += 1;
        }
        assert!(compared >= 10, "{compared} compared");
    }

    /// A line its filing shows apart is reported under its us-gaap item; one
    /// it folds in isn't.
    #[test]
    fn options_report_where_filed() {
        let has = |s: &BalanceSheet, i: crate::item::Item| s.reported().iter().find(|r| r.item == i).map(|r| r.val);
        assert_eq!(has(&Q4_2019_BALANCE_SHEET_AS_FILED, crate::item::Item::RestrictedCashCurrent), Some(246_000_000.0));
        assert_eq!(has(&Q4_2019_BALANCE_SHEET, crate::item::Item::RestrictedCashCurrent), None);
    }

    /// The 2020 10-Qs' restatement of 2019's year-end is the 10-K's sheet
    /// with its separate lines folded in: the same totals, line by line.
    #[test]
    fn the_restatement_is_the_folding() {
        let (filed, restated) = (Q4_2019_BALANCE_SHEET_AS_FILED, Q4_2019_BALANCE_SHEET);
        assert_eq!(filed.folded_prepaid_expenses_and_other_current_assets(), restated.prepaid_expenses_and_other_current_assets);
        assert_eq!(filed.folded_other_assets(), restated.other_assets);
        assert_eq!(filed.folded_accrued_and_other_current_liabilities(), restated.accrued_and_other_current_liabilities);
        assert_eq!(filed.folded_other_long_term_liabilities(), restated.other_long_term_liabilities);
        assert_eq!(filed.total_assets(), restated.total_assets());
        assert_eq!(filed.total_liabilities(), restated.total_liabilities());
    }
}

#[cfg(test)]
mod balance_tests {
    /// Each balance sheet, its first 10-Q's (2010) on, balances as typed:
    /// its assets, as its fields add to them, are its liabilities,
    /// temporary equity and equity, as theirs do. A line a wording left
    /// unread, or read twice, breaks it.
    #[test]
    fn each_balance_sheet_balances() {
        use crate::BalanceSheet as _;
        let sheets = super::filed::balance_sheets();
        assert!(sheets.len() >= 66, "{}", sheets.len());
        assert_eq!(sheets[0].date, chrono::NaiveDate::from_ymd_opt(2010, 6, 30).unwrap());
        for s in sheets {
            let gap = s.total_assets() - s.total_liabilities_and_equity();
            assert!(gap.abs() <= 1.5e6, "{}: assets less liabilities and equity {gap}", s.date);
        }
    }

    /// Each cash flow statement, its first 10-Q's (2010) on, adds up: its
    /// lines, from the period's opening cash, come to the cash it prints at
    /// the period's end. A line a wording left unread, or a figure read from
    /// another column, breaks it.
    #[test]
    fn each_cash_flow_statement_adds_up() {
        let flows = super::filed::cash_flow_statements();
        assert!(flows.len() >= 66, "{}", flows.len());
        assert_eq!(flows[0].date, chrono::NaiveDate::from_ymd_opt(2010, 6, 30).unwrap());
        for c in flows {
            let gap = c.cash_and_cash_equivalents_and_restricted_cash_end_of_period() - c.filed_cash_end_of_period;
            assert!(gap.abs() <= 1.5e6, "{} {:?}: the lines' end less the filed {gap}", c.date, c.period);
        }
    }
}


/// Its quarterly decks' operational summaries (perl/tsla_operations.pl):
/// storage deployed, Superchargers, cumulative deliveries, FSD.
pub mod operations;
/// Its energy: the fleet's draw (estimated) and the storage it deploys.
pub mod energy;

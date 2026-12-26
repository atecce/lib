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
/// Each balance sheet day's cash and marketable securities, from the
/// liquidity table (liquidity.spec): generated.
pub mod liquidity;
/// The same before fiscal 2016, read in millions (liquidity_early.spec):
/// generated; cash_and_marketable_securities() joins the two.
pub mod liquidity_early;

/// Its cash, cash equivalents and marketable securities on every day its
/// liquidity table states, oldest first: liquidity.spec's from fiscal 2016,
/// liquidity_early.spec's before. The early table printed millions to a
/// decimal in filings otherwise in thousands, so it's read in millions;
/// the decision each filing's: a total above a trillion dollars (a table
/// in thousands read as millions, more cash than NVIDIA ever held) is
/// scaled back by a thousand. A test holds every day to the balance sheet.
pub fn cash_and_marketable_securities() -> Vec<crate::disclosures::CashAndMarketableSecurities> {
    let cut = NaiveDate::from_ymd_opt(2015, 4, 1).unwrap();
    let early = liquidity_early::liquidity_early().iter().filter(|c| c.date < cut).copied().map(|mut c| {
        if c.total.abs() > 1e12 { for x in [&mut c.cash_and_cash_equivalents, &mut c.marketable_securities, &mut c.total] { *x /= 1000.0 } }
        c
    });
    let mut out: Vec<_> = early.chain(liquidity::liquidity().iter().copied()).collect();
    out.sort_by_key(|c| c.date);
    out.dedup_by_key(|c| c.date);
    out
}
/// Each filing's intangible assets, gross, amortized and net by class
/// (intangibles.spec): generated.
pub mod intangibles;
/// Each filing's restricted stock units rolled forward: from fiscal 2016
/// (awards.spec) and before (awards_combined.spec), generated; rsus()
/// joins them.
pub mod awards;
pub mod awards_combined;
/// Segment results with depreciation to fiscal 2020: the GPU segment and
/// the whole (segments.rs; filed_segment_depreciation.rs, generated from
/// segment_depreciation.spec).
pub mod segments;
pub use segments::SegmentDepreciation;
pub mod filed_segment_depreciation;

/// Its restricted stock units rolled forward, every filing, oldest first:
/// the combined table's (units beside options) before fiscal 2016, the
/// units' own after. The fiscal 2011–2014 tables count whole shares in
/// filings otherwise in thousands, so a count above five billion (more
/// units than NVIDIA had shares) is that table's, scaled back.
pub fn rsus() -> Vec<crate::disclosures::AwardRollForward> {
    let cut = NaiveDate::from_ymd_opt(2015, 4, 1).unwrap();
    let mut out: Vec<_> = awards_combined::awards_combined().iter().filter(|a| a.date < cut).copied().map(|mut a| {
        if a.beginning.abs() > 5e9 || a.ending.abs() > 5e9 {
            for c in [&mut a.beginning, &mut a.granted, &mut a.vested, &mut a.forfeited, &mut a.ending] { *c /= 1000.0 }
        }
        a
    }).collect();
    out.extend(awards::awards().iter().copied());
    out.sort_by_key(|a| a.date);
    out
}
/// Each filing's stock options rolled forward: a 10-Q's
/// (options_quarterly.spec), a 10-K's last year (options_annual.spec), and
/// from fiscal 2016's 10-K the table shared with the restricted stock units
/// (options_combined.spec), generated; options() joins them.
pub mod options;

/// Its stock options rolled forward, every filing that tables them, oldest
/// first: the options' own tables to fiscal 2016's third quarter, the
/// combined table from fiscal 2016's 10-K (January 31, 2016). Before fiscal
/// 2010 its 10-Qs count whole shares in filings otherwise in thousands, so
/// a count above five billion (more options than NVIDIA had shares) is
/// that table's, scaled back. Fiscal 2010's year also cancelled 28,532,050
/// options bought back in its 2009 tender offer, on a row of its own and
/// not read: those filings' roll-forwards fall short by exactly that.
pub fn options() -> Vec<crate::disclosures::OptionRollForward> {
    let cut = NaiveDate::from_ymd_opt(2016, 1, 31).unwrap();
    let own = options::options_quarterly().iter().chain(options::options_annual()).filter(|o| o.date < cut);
    let combined = options::options_combined().iter().filter(|o| o.date >= cut);
    let mut out: Vec<_> = own.chain(combined).copied().map(|mut o| {
        if o.beginning.abs() > 5e9 || o.ending.abs() > 5e9 {
            for c in [&mut o.beginning, &mut o.granted, &mut o.exercised, &mut o.cancelled, &mut o.ending] { *c /= 1000.0 }
        }
        o
    }).collect();
    out.sort_by_key(|o| o.date);
    out.dedup_by_key(|o| o.date);
    out
}

/// What comes due year by year: operating lease payments
/// (lease_maturities.spec) and the intangibles' amortization to come
/// (amortization.spec): generated.
pub mod maturities;

/// Each filing's inventories by stage (inventories.spec).
pub mod inventories;
/// Each filing's product warranty roll-forward (warranty.spec).
pub mod warranty;

/// Property, plant and equipment by category (property.rs), each filing's
/// as filed (filed_property.rs, from property.spec).
pub mod property;
pub mod filed_property;
/// Its commitments note's schedule, by element (filed_commitments.rs).
pub mod filed_commitments;

/// Its commitments at its latest filing, as its note states them (US$):
/// (what, to whom, the total). Supply and capacity (wafers, memory,
/// packaging), cloud service agreements (compute it buys back from
/// clouds), data center leases not yet commenced, equity investments it's
/// committed to, capital expenditure obligations.
pub fn commitments() -> (Option<chrono::NaiveDate>, Vec<(&'static str, &'static str, f64)>) {
    let Some(c) = filed_commitments::future_commitments().last() else { return (None, Vec::new()) };
    let rows = [
        ("supply and capacity", "NVIDIA's suppliers", c.other_commitment_supply_and_capacity_commitments),
        ("cloud service agreements", "clouds NVIDIA buys compute from", c.other_commitment_cloud_service_agreement_commitments),
        ("data center leases not yet commenced", "NVIDIA's landlords", c.other_commitment_data_center_lease_not_yet_commenced),
        ("equity investments", "companies NVIDIA has committed to invest in", c.other_commitment_equity_investment_commitments),
        ("capital expenditures", "NVIDIA's equipment makers", c.other_commitment_capital_expenditure_obligations),
    ];
    (Some(c.date), rows.into_iter().filter_map(|(what, to, v)| Some((what, to, Option::<f64>::from(v)?))).collect())
}
/// Each filing's stock-based compensation by function (stock_compensation.spec).
pub mod stock_compensation;

/// Each filing's dividends per share, as filed (dividends.spec and, from
/// 2019, dividends_in_label.spec).
pub mod dividends;

/// Its own notes' tables, typed: accrued and other current liabilities,
/// other long-term liabilities and other income by kind.
pub mod disclosures;
pub use disclosures::{AccruedAndOtherCurrentLiabilities, OtherIncome, OtherLongTermLiabilities};

/// Revenue by market platform, by region and by segment, each filing's,
/// typed (crate::breakdown::Breakdown).
pub mod breakdowns;
pub use breakdowns::{RevenueByMarketPlatform, RevenueByRegion, RevenueBySegment};

/// Each filing's breakdowns as filed, synthesized from the filings' text
/// (perl/literals.pl and this module's breakdown specs).
pub mod filed_breakdowns;

/// Its revenue each quarter by market platform, by region and by segment
/// (breakdowns.rs), as charts name them ("revenue:product=Data Center",
/// "revenue:geography=Taiwan"): the library's own, for any device.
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
pub const SPLITS: &[(NaiveDate, f64)] = &[(NaiveDate::from_ymd_opt(2000, 6, 27).unwrap(), 2.0), (NaiveDate::from_ymd_opt(2001, 9, 17).unwrap(), 2.0), (NaiveDate::from_ymd_opt(2006, 4, 7).unwrap(), 2.0), (NaiveDate::from_ymd_opt(2007, 9, 11).unwrap(), 1.5), (NaiveDate::from_ymd_opt(2021, 7, 20).unwrap(), 4.0), (NaiveDate::from_ymd_opt(2024, 6, 10).unwrap(), 10.0)];

/// The stock's daily closes as traded, oldest first (days since 1970):
/// the compiled closes (crate::prices) with their adjustment for splits and
/// dividends (the filed, by their estimated ex-dividend days) undone.
/// Empty where the binary has no closes.
pub fn actual_closes() -> Vec<(i32, f64)> {
    if let Some(t) = crate::prices::traded("NVDA") { return t.iter().map(|r| (r.day, r.close)).collect() }
    let closes = crate::prices::closes("NVDA");
    let Some(&(last, _)) = closes.last() else { return Vec::new() };
    let quarterly = crate::prices::with_unfiled(crate::prices::quarterly_dividends(&crate::disclosures::dividends_per_share(&[dividends::dividends_per_share(), dividends::dividends_per_share_in_label()])), crate::prices::date(last));
    crate::prices::actual(&closes, SPLITS, &crate::prices::ex_dividends(&quarterly, SPLITS))
}

use crate::Annual;
use crate::annual as year;

/// Who this company is with each regulator it files with (company.rs
/// dispatches its own elements, names and corrections by these).
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1045810)];
/// It designs and sells chips and the systems built of them.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

pub struct BalanceSheet {
    pub date: NaiveDate,

    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: f64,
    pub accounts_receivable_net: f64,
    pub inventories: f64,
    pub prepaid_expenses_and_other_current_assets: f64,

    pub property_and_equipment_net: f64,
    pub operating_lease_assets: Option<f64>,
    pub goodwill: f64,
    pub intangible_assets_net: Option<f64>,
    pub deferred_income_tax_assets: Option<f64>,
    pub other_assets: f64,

    pub accounts_payable: f64,
    pub accrued_and_other_current_liabilities: f64,
    pub short_term_debt: Option<f64>,

    pub long_term_debt: Option<f64>,
    pub long_term_operating_lease_liabilities: Option<f64>,
    pub other_long_term_liabilities: Option<f64>,

    // Lines a filing shows apart, or doesn't have (None): the marketable
    // equity securities and the non-marketable ones NVIDIA's balance sheet
    // shows on lines of their own from fiscal 2026.
    pub marketable_equity_securities: Option<f64>,
    pub non_marketable_securities: Option<f64>,
    /// Capital lease obligations due after a year (fiscal 2009-2016: its
    /// Santa Clara buildings; us-gaap's CapitalLeaseObligationsNoncurrent).
    pub capital_lease_obligations_long_term: Option<f64>,
    /// The convertible notes' conversion obligation, between liabilities
    /// and equity (fiscal 2016-2019: temporary equity, us-gaap's
    /// TemporaryEquityCarryingAmountAttributableToParent).
    pub convertible_debt_conversion_obligation: Option<f64>,

    /// Total shareholders' equity, as filed: with the liabilities, what
    /// the assets come to (a test).
    pub shareholders_equity: f64,
}

impl BalanceSheet {
    /// The sheet's other side: liabilities and shareholders' equity.
    pub fn total_liabilities_and_equity(&self) -> f64 {
        BS::total_liabilities(self) + self.convertible_debt_conversion_obligation.unwrap_or(0.0) + self.shareholders_equity
    }
}

impl Statement for BalanceSheet {
    fn ticker(&self) -> Ticker {
        Ticker::new("NVDA")
    }
    fn period(&self) -> Period {
        Period::PointInTime
    }
}

impl BS for BalanceSheet {
    fn total_assets(&self) -> f64 {
        self.total_current_assets()
            + self.property_and_equipment_net
            + self.operating_lease_assets.unwrap_or(0.0)
            + self.goodwill
            + self.intangible_assets_net.unwrap_or(0.0)
            + self.deferred_income_tax_assets.unwrap_or(0.0)
            + self.non_marketable_securities.unwrap_or(0.0)
            + self.other_assets
    }
    fn total_liabilities(&self) -> f64 {
        self.total_current_liabilities()
            + self.long_term_debt.unwrap_or(0.0)
            + self.long_term_operating_lease_liabilities.unwrap_or(0.0)
            + self.other_long_term_liabilities.unwrap_or(0.0)
            + self.capital_lease_obligations_long_term.unwrap_or(0.0)
    }
}

impl CBS for BalanceSheet {
    fn total_current_assets(&self) -> f64 {
        self.cash_and_cash_equivalents
            + self.marketable_securities
            + self.marketable_equity_securities.unwrap_or(0.0)
            + self.accounts_receivable_net
            + self.inventories
            + self.prepaid_expenses_and_other_current_assets
    }
    fn total_current_liabilities(&self) -> f64 {
        self.accounts_payable
            + self.accrued_and_other_current_liabilities
            + self.short_term_debt.unwrap_or(0.0)
    }
}

pub struct IncomeStatement {
    pub ticker: Ticker,
    pub date: NaiveDate,
    pub p: Period,

    pub revenue: f64,
    pub cost_of_revenue: f64,

    pub research_and_development: f64,
    pub sales_general_and_administrative: f64,

    pub interest_income: Option<f64>,
    pub interest_expense: Option<f64>,
    pub other_income_net: f64,

    pub income_tax_expense: Option<f64>,

    /// An operating expense of one quarter's (None where a filing has no
    /// such line): the Arm acquisition's termination cost, in fiscal 2023.
    pub acquisition_termination_cost: Option<f64>,
    /// The other one-off operating lines a filing has, added: restructuring,
    /// goodwill's amortization (to fiscal 2004), acquisition charges,
    /// settlements, in-process R&D, a stock option exchange.
    pub other_operating_charges: Option<f64>,
    /// The cumulative effect of a change in accounting principle, net of
    /// tax (fiscal 2007), after income tax.
    pub cumulative_effect_of_accounting_change: Option<f64>,
    /// A non-operating charge on a line of its own: the convertible
    /// debentures' redemption expense (fiscal 2004).
    pub other_non_operating_charges: Option<f64>,
}

impl Statement for IncomeStatement {
    fn ticker(&self) -> Ticker {
        self.ticker
    }
    fn period(&self) -> Period {
        self.p
    }
}

impl IS for IncomeStatement {
    fn income_before_income_tax(&self) -> f64 {
        self.operating_income() + self.total_other_income_net()
    }
    fn net_income(&self) -> f64 {
        self.income_before_income_tax() - self.income_tax_expense.unwrap_or(0.0) + self.cumulative_effect_of_accounting_change.unwrap_or(0.0)
    }
}

impl OIS for IncomeStatement {
    /// NVIDIA's "Operating income": gross profit less operating expenses.
    fn operating_income(&self) -> f64 {
        self.gross_profit() - self.total_operating_expenses()
    }
}

impl MIS for IncomeStatement {
    fn gross_profit(&self) -> f64 {
        self.revenue - self.cost_of_revenue
    }
    fn total_operating_expenses(&self) -> f64 {
        self.research_and_development + self.sales_general_and_administrative + self.acquisition_termination_cost.unwrap_or(0.0)
            + self.other_operating_charges.unwrap_or(0.0)
    }
}

impl IncomeStatement {
    pub fn total_other_income_net(&self) -> f64 {
        self.interest_income.unwrap_or(0.0) + self.interest_expense.unwrap_or(0.0) + self.other_income_net + self.other_non_operating_charges.unwrap_or(0.0)
    }
}

pub struct CashFlowStatement {
    pub ticker: Ticker,
    pub date: NaiveDate,
    pub p: Period,

    pub net_income: f64,

    pub stock_based_compensation_expense: f64,
    pub depreciation_and_amoritization: f64,
    pub deferred_income_taxes: Option<f64>,
    pub gains_on_non_marketable_equity_securities_and_publicly_held_equity_securities_net: Option<f64>,
    pub other: Option<f64>,

    pub accounts_receivable: f64,
    pub inventories: f64,
    pub prepaid_expenses_and_other_assets:f64,
    pub accounts_payable: f64,
    pub accrued_and_other_current_liabilities: f64,
    pub other_long_term_liabilities: Option<f64>,

    pub proceeds_from_maturities_of_marketable_securities: f64,
    pub proceeds_from_sales_of_marketable_securities: Option<f64>,
    pub proceeds_from_sales_of_non_marketable_equity_securities: Option<f64>,
    pub purchases_of_marketable_securities: f64,
    pub purchases_related_to_property_and_equipment_and_intangible_assets: f64,
    pub purchases_of_non_marketable_equity_securities: Option<f64>,
    pub acquisitions_net_of_cash_acquired: Option<f64>,

    pub proceeds_related_to_employee_stock_plans: f64,
    pub payments_related_to_repurchases_of_common_stock: Option<f64>,
    pub payments_related_to_employee_stock_plan_taxes: Option<f64>,
    pub dividends_paid: Option<f64>,
    pub principal_payments_on_property_and_equipment_and_intangible_assets: Option<f64>,
    pub repayment_of_debt: Option<f64>,

    pub cash_and_cash_equivalents_at_beginning_of_period: f64,

    pub cash_paid_for_income_taxes_net: Option<f64>,
    /// Cash at the period's end as the statement prints it.
    pub filed_cash_end_of_period: f64,

    // Lines of some years only, each in its section (None in the others).
    // Operating: a year's lesser non-cash lines (bad debts, in-process
    // R&D, debt discounts' amortization, gains and losses on disposals
    // and investments, impairments, restructuring, the Arm acquisition's
    // termination cost...); the tax benefits of stock compensation
    // (2002-2016).
    pub other_non_cash_items: Option<f64>,
    pub tax_benefits_from_stock_based_compensation: Option<f64>,
    // Investing: restricted cash deposited and released (2002); long-lived
    // assets and investments sold (2014-2018); payments under a patent
    // licensing arrangement (2008-2011); the headquarters' development
    // costs the banks reimbursed (2016).
    pub changes_in_restricted_cash: Option<f64>,
    pub proceeds_from_sales_of_long_lived_assets_and_investments: Option<f64>,
    pub payments_under_patent_licensing_arrangement: Option<f64>,
    pub reimbursement_of_headquarters_building_costs: Option<f64>,
    // Financing: debt issued and its costs; stock options bought back
    // (2009); warrants sold (2014); common stock sold (2002); lease
    // financings (2002-2003); stock compensation's excess tax benefits
    // (2006-2013).
    pub proceeds_from_issuance_of_debt: Option<f64>,
    pub payments_for_debt_issuance_costs: Option<f64>,
    pub payments_related_to_stock_option_purchase: Option<f64>,
    pub proceeds_from_sale_of_common_stock_warrants: Option<f64>,
    pub proceeds_from_sale_of_common_stock: Option<f64>,
    pub lease_financing: Option<f64>,
    pub excess_tax_benefits_from_stock_based_compensation: Option<f64>,
    // And financing's own "Other" line, the second "Other" in a statement
    // (the first is operating's); convertible note hedges bought (2014).
    pub other_financing: Option<f64>,
    /// Investing's own "Other" line, where all three sections have one.
    pub other_investing: Option<f64>,
    pub purchases_of_convertible_note_hedges: Option<f64>,
}

/// The sum of a statement's lines of some years only.
fn some(lines: &[Option<f64>]) -> f64 {
    lines.iter().map(|v| v.unwrap_or(0.0)).sum()
}

impl Statement for CashFlowStatement {
    fn ticker(&self) -> Ticker {
        self.ticker
    }
    fn period(&self) -> Period {
        self.p
    }
}

impl CashFlowStatement {
    fn net_cash_provided_by_operating_activities(&self) -> f64 {
        self.net_income
            + self.stock_based_compensation_expense
            + self.depreciation_and_amoritization
            + self.deferred_income_taxes.unwrap_or(0.0)
            + self.gains_on_non_marketable_equity_securities_and_publicly_held_equity_securities_net.unwrap_or(0.0)
            + self.other.unwrap_or(0.0)

            + self.accounts_receivable
            + self.inventories
            + self.prepaid_expenses_and_other_assets
            + self.accounts_payable
            + self.accrued_and_other_current_liabilities
            + self.other_long_term_liabilities.unwrap_or(0.0)
            + some(&[self.other_non_cash_items, self.tax_benefits_from_stock_based_compensation])
    }
    fn net_cash_used_in_investing_activities(&self) -> f64 {
        self.proceeds_from_maturities_of_marketable_securities
            + self.proceeds_from_sales_of_marketable_securities.unwrap_or(0.0)
            + self.proceeds_from_sales_of_non_marketable_equity_securities.unwrap_or(0.0)
            + self.purchases_of_marketable_securities
            + self.purchases_related_to_property_and_equipment_and_intangible_assets
            + self.purchases_of_non_marketable_equity_securities.unwrap_or(0.0)
            + self.acquisitions_net_of_cash_acquired.unwrap_or(0.0)
            + some(&[
                self.changes_in_restricted_cash,
                self.proceeds_from_sales_of_long_lived_assets_and_investments,
                self.payments_under_patent_licensing_arrangement,
                self.reimbursement_of_headquarters_building_costs,
                self.other_investing,
            ])
    }
    fn net_cash_used_in_financing_activities(&self) -> f64 {
        self.proceeds_related_to_employee_stock_plans
            + self.payments_related_to_repurchases_of_common_stock.unwrap_or(0.0)
            + self.payments_related_to_employee_stock_plan_taxes.unwrap_or(0.0)
            + self.dividends_paid.unwrap_or(0.0)
            + self.principal_payments_on_property_and_equipment_and_intangible_assets.unwrap_or(0.0)
            + self.repayment_of_debt.unwrap_or(0.0)
            + some(&[
                self.proceeds_from_issuance_of_debt,
                self.payments_for_debt_issuance_costs,
                self.payments_related_to_stock_option_purchase,
                self.proceeds_from_sale_of_common_stock_warrants,
                self.proceeds_from_sale_of_common_stock,
                self.lease_financing,
                self.excess_tax_benefits_from_stock_based_compensation,
                self.other_financing,
                self.purchases_of_convertible_note_hedges,
            ])
    }
    fn change_in_cash_and_cash_equivalents(&self) -> f64 {
        self.net_cash_provided_by_operating_activities()
            + self.net_cash_used_in_investing_activities()
            + self.net_cash_used_in_financing_activities()
    }

    /// Cash at the period's end, as the statement's lines add to it: its
    /// filed_cash_end_of_period (a test).
    pub fn cash_and_cash_equivalents_at_end_of_period(&self) -> f64 {
        self.change_in_cash_and_cash_equivalents() + self.cash_and_cash_equivalents_at_beginning_of_period
    }
}

impl_reported! {
    CashFlowStatement,
    [
        NetIncome => field net_income,
        StockBasedCompensationExpense => field stock_based_compensation_expense,
        DepreciationAndAmoritization => field depreciation_and_amoritization,
        DeferredIncomeTaxes => option deferred_income_taxes,
        GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet => option gains_on_non_marketable_equity_securities_and_publicly_held_equity_securities_net,
        Other => option other,
        AccountsReceivable => field accounts_receivable,
        ChangeInInventories => field inventories,
        PrepaidExpensesAndOtherAssets => field prepaid_expenses_and_other_assets,
        ChangeInAccountsPayable => field accounts_payable,
        ChangeInAccruedAndOtherCurrentLiabilities => field accrued_and_other_current_liabilities,
        ChangeInOtherLongTermLiabilities => option other_long_term_liabilities,
        NetCashProvidedByOperatingActivities => method net_cash_provided_by_operating_activities,
        ProceedsFromMaturitiesOfMarketableSecurities => field proceeds_from_maturities_of_marketable_securities,
        ProceedsFromSalesOfMarketableSecurities => option proceeds_from_sales_of_marketable_securities,
        ProceedsFromSalesOfNonMarketableEquitySecurities => option proceeds_from_sales_of_non_marketable_equity_securities,
        PurchasesOfMarketableSecurities => field purchases_of_marketable_securities,
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => field purchases_related_to_property_and_equipment_and_intangible_assets,
        PurchasesOfNonMarketableEquitySecurities => option purchases_of_non_marketable_equity_securities,
        AcquisitionsNetOfCashAcquired => option acquisitions_net_of_cash_acquired,
        NetCashUsedInInvestingActivities => method net_cash_used_in_investing_activities,
        NetCashUsedInFinancingActivities => method net_cash_used_in_financing_activities,
        ProceedsRelatedToEmployeeStockPlans =>  field proceeds_related_to_employee_stock_plans,
        PaymentsRelatedToRepurchasesOfCommonStock => option payments_related_to_repurchases_of_common_stock,
        PaymentsRelatedToEmployeeStockPlanTaxes => option payments_related_to_employee_stock_plan_taxes,
        DividendsPaid => option dividends_paid,
        PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets => option principal_payments_on_property_and_equipment_and_intangible_assets,
        RepaymentOfDebt => option repayment_of_debt,
        ChangeInCashAndCashEquivalents => method change_in_cash_and_cash_equivalents,
    ]
}

impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_cash_equivalents,
        MarketableSecurities => field marketable_securities,
        EquitySecuritiesFvNi => option marketable_equity_securities,
        AccountsReceivableNet => field accounts_receivable_net,
        Inventories => field inventories,
        PrepaidExpensesAndOtherCurrentAssets => field prepaid_expenses_and_other_current_assets,
        TotalCurrentAssets => method total_current_assets,
        PropertyAndEquipmentNet => field property_and_equipment_net,
        OperatingLeaseAssets => option operating_lease_assets,
        Goodwill => field goodwill,
        IntangibleAssetsNet => option intangible_assets_net,
        DeferredIncomeTaxAssets => option deferred_income_tax_assets,
        OtherAssets => field other_assets,
        TotalAssets => method total_assets,
        AccountsPayable => field accounts_payable,
        AccruedAndOtherCurrentLiabilities => field accrued_and_other_current_liabilities,
        ShortTermDebt => option short_term_debt,
        TotalCurrentLiabilities => method total_current_liabilities,
        LongTermDebt => option long_term_debt,
        LongTermOperatingLeaseLiabilities => option long_term_operating_lease_liabilities,
        OtherLongTermLiabilities => option other_long_term_liabilities,
        TotalLiabilities => method total_liabilities,
        StockholdersEquity => field shareholders_equity,
    ]
}

impl_reported! {
    IncomeStatement,
    [
        Revenue => field revenue,
        CostOfRevenue => field cost_of_revenue,
        GrossProfit => method gross_profit,
        ResearchAndDevelopment => field research_and_development,
        SalesGeneralAndAdministrative => field sales_general_and_administrative,
        TotalOperatingExpenses => method total_operating_expenses,
        OperatingIncome => method operating_income,
        InterestIncome => option interest_income,
        InterestExpense => option interest_expense,
        OtherIncomeNet => field other_income_net,
        TotalOtherIncomeNet => method total_other_income_net,
        IncomeBeforeIncomeTax => method income_before_income_tax,
        IncomeTaxExpense => option income_tax_expense,
        NetIncome => method net_income,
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
        self.net_cash_used_in_financing_activities()
    }
}

/// The item one of NVIDIA's own elements reports: its purchases of property,
/// equipment and intangible assets, its capital expenditure, carry its own.
pub fn item(tag: &str) -> Option<crate::item::Item> {
    match tag {
        "nvda_PurchasesOfPropertyAndEquipmentAndIntangibleAssets" =>
            Some(crate::item::Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets),
        _ => None,
    }
}

/// Fiscal 1999–2010 (years end on the last Sunday of January), from
/// NVIDIA's first 10-K, three months after its IPO on January 22, 1999, to
/// the last before rendered XBRL statements: each from its own 10-K's
/// statement of stockholders' equity (2010's from its XBRL pages), as
/// first reported. `prior_equity` differs from the year before's own where
/// a later 10-K restated it: fiscal 2001 in the 2002 10-K, after the audit
/// committee's review of earlier accounting ($405.7M to $407.1M), and
/// fiscal 2006 in the 2007 10-K, for options backdating ($1,457.8M to
/// $1,496.0M). Shares are outstanding at the year end, before later splits
/// (2:1 in June 2000, September 2001 and April 2006, 3:2 in September 2007).
/// The workbooks in this directory are EDGAR Online's renderings of the
/// same 10-Ks.
pub const BEFORE_XBRL: [Annual; 12] = [
    year(1999, 1, 31, 4.130, 64.209, Some(8.610), 28.743001, "0000929624-99-000772"),
    year(2000, 1, 30, 38.098, 124.563, Some(64.209), 31.100157, "0001012870-00-001346"),
    year(2001, 1, 28, 99.937, 405.714, Some(124.563), 68.457617, "0001012870-01-500492"),
    year(2002, 1, 27, 176.924, 763.819, Some(407.107), 149.553130, "0001012870-02-002262"),
    year(2003, 1, 26, 90.799, 932.687, Some(763.819), 157.790022, "0001045969-03-001196"),
    year(2004, 1, 25, 74.419, 1051.185, Some(932.687), 164.145787, "0001045810-04-000007"),
    year(2005, 1, 30, 100.356, 1178.268, Some(1051.185), 167.089545, "0001045810-05-000008"),
    year(2006, 1, 29, 302.586, 1457.756, Some(1178.268), 171.477456, "0001045810-06-000014"),
    year(2007, 1, 28, 448.834, 2006.919, Some(1495.992), 360.988504, "0001045810-07-000008"),
    year(2008, 1, 27, 797.645, 2617.912, Some(2006.919), 557.102588, "0001045810-08-000011"),
    year(2009, 1, 25, -30.041, 2394.652, Some(2617.912), 538.460766, "0001045810-09-000013"),
    year(2010, 1, 31, -67.987, 2665.140, Some(2394.652), 561.465851, "0001045810-10-000006"),
];

#[cfg(test)]
mod own_element_tests {
    #[test]
    fn its_own_elements() {
        assert_eq!(super::item("nvda_PurchasesOfPropertyAndEquipmentAndIntangibleAssets"),
                   Some(crate::item::Item::PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets));
    }
}


#[cfg(test)]
mod before_xbrl_tests {
    use super::BEFORE_XBRL;

    /// Each 10-K's prior equity is the year before's own, except where a
    /// later 10-K restated it: fiscal 2001 (in the 2002 10-K) and fiscal
    /// 2006 (in the 2007 10-K, options backdating).
    #[test]
    fn prior_equity_chains_but_for_the_restatements() {
        for w in BEFORE_XBRL.windows(2) {
            let (before, y) = (&w[0], &w[1]);
            let prior = y.prior_equity.unwrap();
            match y.year_end.format("%Y").to_string().as_str() {
                "2002" => assert_eq!((before.equity, prior), (405.714, 407.107)),
                "2007" => assert_eq!((before.equity, prior), (1457.756, 1495.992)),
                _ => assert_eq!(before.equity, prior, "{}", y.year_end),
            }
        }
    }

    /// Years in order, and no net income larger than its equity (a value
    /// read from the wrong column would be).
    #[test]
    fn years_are_in_order_and_net_income_is_less_than_equity() {
        for w in BEFORE_XBRL.windows(2) {
            assert!(w[0].year_end < w[1].year_end);
        }
        for y in &BEFORE_XBRL {
            assert!(y.net_income.abs() < y.equity, "{}", y.year_end);
        }
    }
}

#[cfg(test)]
mod filed_tests {
    use super::*;

    /// Where a filing's income statement and cash flows cover one period (a
    /// 10-K's year, a first quarter's three months), the income statement's
    /// net income is the cash flows' first line.
    #[test]
    fn each_filings_statements_agree() {
        use crate::IncomeStatement as _;
        let (incomes, flows) = (filed::income_statements(), filed::cash_flow_statements());
        let mut compared = 0;
        for i in incomes {
            // The cash flows of the same filing: its date.
            let Some(c) = flows.iter().find(|c| c.date == i.date) else { continue };
            if i.p != c.p { continue }
            assert!((i.net_income() - c.net_income).abs() < 1.0, "{}: income statement {} against cash flows {}", i.date, i.net_income(), c.net_income);
            compared += 1;
        }
        assert!(compared >= 10, "{compared} compared");
    }
}

#[cfg(test)]
mod balance_tests {
    /// Each balance sheet balances: its assets, as its fields add to them,
    /// are its liabilities, as theirs do, and its shareholders' equity.
    #[test]
    fn each_balance_sheet_balances() {
        use crate::BalanceSheet as _;
        let sheets = super::filed::balance_sheets();
        assert!(sheets.len() >= 100, "{}", sheets.len());
        for s in sheets {
            let gap = s.total_assets() - s.total_liabilities_and_equity();
            assert!(gap.abs() <= 1.5e6, "{}: assets less liabilities and equity {gap}", s.date);
        }
    }
}

#[cfg(test)]
mod cash_flow_tests {
    /// Each cash flow statement, 2002 on, adds up: its lines, from the
    /// period's opening cash, come to the cash it prints at the period's
    /// end. A line a wording left unread, or read twice, breaks it.
    #[test]
    fn each_cash_flow_statement_adds_up() {
        let flows = super::filed::cash_flow_statements();
        assert!(flows.len() >= 100, "{}", flows.len());
        for c in flows {
            let gap = c.cash_and_cash_equivalents_at_end_of_period() - c.filed_cash_end_of_period;
            assert!(gap.abs() <= 1.5e6, "{} {:?}: the lines' end less the filed {gap}", c.date, c.p);
        }
    }
}

/// Its people from its insiders' Form 4s (crate::person): generated.
pub mod people;

#[cfg(test)]
mod option_tests {
    use super::*;

    /// Its options rolled forward from fiscal 2002 to 2018: most filings'
    /// add up (start + granted + exercised + cancelled = end, as filed); the
    /// whole-share 10-Qs scaled back to the filings' thousands; the year to
    /// October 30, 2011 as filed: 44,001 thousand at the start, 6,271
    /// granted, 13,714 exercised, 1,514 cancelled, 35,044 at the end, the
    /// grants at $16.22; fiscal 2011's 10-K, in whole shares: 44,001,458 at
    /// its end at $12.88.
    #[test]
    fn options_roll_forward() {
        let all = options();
        assert!(all.len() >= 45, "{}", all.len());
        // Fiscal 2010's tender: short by its 28,532,050 options exactly.
        let tender = |o: &&crate::disclosures::OptionRollForward| {
            let short = o.beginning + o.granted + o.exercised + o.cancelled - o.ending;
            (short - 28_532_050.0).abs() <= 1e3
        };
        let adding = all.iter().filter(|o| o.adds_up() || tender(o)).count();
        assert!(adding * 10 >= all.len() * 9, "{adding} of {}", all.len());
        assert!(all.iter().all(|o| o.beginning.abs() < 5e9 && o.ending.abs() < 5e9));
        let at = |y, m, d| all.iter().find(|o| o.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        let q = at(2011, 10, 30);
        assert_eq!((q.beginning, q.granted, q.exercised, q.cancelled, q.ending), (44_001e3, 6_271e3, -13_714e3, -1_514e3, 35_044e3));
        assert_eq!(q.granted_price, 16.22);
        let k = at(2011, 1, 30);
        assert_eq!((k.ending, k.ending_price), (44_001_458.0, 12.88));
    }
}

#[cfg(test)]
mod liquidity_tests {
    use super::*;

    /// Every liquidity day before fiscal 2016 that the balance sheet also
    /// states agrees with it, to the early table's rounding (a tenth of a
    /// million): cash and equivalents, marketable securities, their sum the
    /// total; fiscal 2010's year end as filed ($447.2m, $1,281.0m, $1,728.2m).
    #[test]
    fn early_liquidity_against_the_balance_sheet() {
        let all = cash_and_marketable_securities();
        let early: Vec<_> = all.iter().filter(|c| c.date < NaiveDate::from_ymd_opt(2015, 4, 1).unwrap()).collect();
        assert!(early.len() >= 30, "{}", early.len());
        let mut checked = 0;
        for c in &early {
            assert!((c.cash_and_cash_equivalents + c.marketable_securities - c.total).abs() <= 0.2e6, "{}", c.date);
            if let Some(b) = filed::balance_sheets().iter().find(|b| b.date == c.date) {
                checked += 1;
                assert!((b.cash_and_cash_equivalents - c.cash_and_cash_equivalents).abs() <= 0.1e6, "{}: {} vs {}", c.date, b.cash_and_cash_equivalents, c.cash_and_cash_equivalents);
                assert!((b.marketable_securities - c.marketable_securities).abs() <= 0.1e6, "{}", c.date);
            }
        }
        assert!(checked >= 25, "{checked}");
        let y = early.iter().find(|c| c.date == NaiveDate::from_ymd_opt(2010, 1, 31).unwrap()).unwrap();
        assert_eq!((y.cash_and_cash_equivalents, y.marketable_securities, y.total), (447.2e6, 1_281.0e6, 1_728.2e6));
    }
}

/// Each 10-K's provision for income taxes by jurisdiction and kind
/// (tax_provision.spec): generated.
pub mod tax_provision;

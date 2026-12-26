//! Apple's statements as it presents them (10-Q for the quarter ended
//! March 28, 2026, `src/companies/aapl/10Q-Q2-2026-as-filed.pdf`; the same filing is
//! 0000320193-26-000013 in the EDGAR cache). Totals are computed from their
//! parts, so a total that disagrees with the filing's is a reading error.
//! Notes on the company: `README.md` here.

use crate::Ticker;
use crate::Period;
use crate::Statement;
use crate::BalanceSheet as BS;
use crate::IncomeStatement as IS;
use crate::ClassifiedBalanceSheet as CBS;
use crate::OperatingIncomeStatement as OIS;
use crate::MultiStepIncomeStatement as MIS;

use chrono::NaiveDate;

/// Every 10-Q's and 10-K's statements as filed, synthesized from the
/// filings' text (perl/literals.pl and this module's specs).
pub mod filed;
/// Each filing's earnings per share and the shares behind them
/// (earnings_per_share.spec): generated.
pub mod earnings_per_share;
/// Each filing's gross margin and its percentage, from the management's
/// discussion, to fiscal 2018 (gross_margin.spec): generated.
pub mod gross_margin;
/// Each filing's gross margin by kind, products and services, in dollars
/// and percentages, from fiscal 2019 (gross_margin_by_kind.spec,
/// gross_margin_percent_by_kind.spec): generated.
pub mod gross_margin_by_kind;
/// Each filing's restricted stock units rolled forward (awards.spec):
/// generated.
pub mod awards;
/// Each filing's cash, cash equivalents and marketable securities by type
/// (securities.spec): generated.
pub mod securities;
/// What comes due year by year: lease payments (lease_maturities.spec),
/// term debt principal (debt_maturities.spec), intangible assets'
/// amortization (intangible_amortization.spec) and unconditional purchase
/// obligations (purchase_obligations.spec): generated.
pub mod maturities;
/// Each filing's share-based compensation and its tax benefit
/// (share_based_compensation.spec): generated.
pub mod share_based_compensation;

/// Net sales by product and by region, and the segments' results, each
/// filing's, typed (crate::breakdown::Breakdown).
pub mod breakdowns;
pub use breakdowns::{NetSalesByCategory, NetSalesBySegment, NetSalesBySegmentEarly, SegmentResults};

/// Each filing's breakdowns as filed, synthesized from the filings' text
/// (perl/literals.pl and this module's breakdown specs).
pub mod filed_breakdowns;
/// Net sales by segment before Greater China was one, to fiscal 2012
/// (net_sales_by_segment_early.spec): generated.
pub mod filed_breakdowns_early;

/// Each filing's dividends per share, as filed (dividends.spec).
pub mod dividends;

/// Each filing's product warranty roll-forward (warranty.spec).
pub mod warranty;

/// Property, plant and equipment by category (property.rs), each filing's
/// as filed (filed_property.rs, from property.spec).
pub mod property;
pub mod filed_property;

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

/// Its revenue and operating income, each quarter, by product and by
/// region (breakdowns.rs), as charts name them ("revenue:product=iPhone",
/// "income:geography=Americas"): the library's own, for any device.
pub fn breakdowns() -> Vec<(String, Vec<(NaiveDate, f64)>)> {
    breakdowns::breakdowns()
}

/// The stock's splits: the day each took effect and its ratio (public
/// record; the closes' adjustment for them is undone by these).
pub const SPLITS: &[(NaiveDate, f64)] = &[(NaiveDate::from_ymd_opt(1987, 6, 16).unwrap(), 2.0), (NaiveDate::from_ymd_opt(2000, 6, 21).unwrap(), 2.0), (NaiveDate::from_ymd_opt(2005, 2, 28).unwrap(), 2.0), (NaiveDate::from_ymd_opt(2014, 6, 9).unwrap(), 7.0), (NaiveDate::from_ymd_opt(2020, 8, 31).unwrap(), 4.0)];

/// The stock's daily closes as traded, oldest first (days since 1970):
/// the compiled closes (crate::prices) with their adjustment for splits and
/// dividends (the filed, by their estimated ex-dividend days) undone.
/// Empty where the binary has no closes.
pub fn actual_closes() -> Vec<(i32, f64)> {
    if let Some(t) = crate::prices::traded("AAPL") { return t.iter().map(|r| (r.day, r.close)).collect() }
    let closes = crate::prices::closes("AAPL");
    let Some(&(last, _)) = closes.last() else { return Vec::new() };
    let quarterly = crate::prices::with_unfiled(crate::prices::quarterly_dividends(dividends::dividends_per_share()), crate::prices::date(last));
    crate::prices::actual(&closes, SPLITS, &crate::prices::ex_dividends(&quarterly, SPLITS))
}

/// Who this company is with each regulator it files with (company.rs
/// dispatches its own elements, names and corrections by these).
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(320193)];
/// It designs and sells devices and the services on them.
pub const BUSINESS: crate::company::Business = crate::company::Business::Operator;

pub struct BalanceSheet {
    pub date: NaiveDate,

    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: f64,
    pub accounts_receivable_net: f64,
    /// Amounts Apple's contract manufacturers owe it for components it
    /// sold them: Apple buys parts in bulk and resells them to the
    /// assemblers, a line peculiar to it.
    pub vendor_non_trade_receivables: Option<f64>,
    pub inventories: f64,
    /// Deferred tax assets, current (to fiscal 2015, when they became
    /// non-current).
    pub deferred_tax_assets: Option<f64>,
    pub other_current_assets: f64,

    /// Long-term marketable securities (from fiscal 2007).
    pub non_current_marketable_securities: Option<f64>,
    pub property_plant_and_equipment_net: f64,
    /// Goodwill, apart to fiscal 2017.
    pub goodwill: Option<f64>,
    pub intangible_assets_net: Option<f64>,
    pub other_non_current_assets: f64,

    pub accounts_payable: f64,
    pub other_current_liabilities: f64,
    /// Deferred revenue, current (from fiscal 2008; in accrued expenses before).
    pub deferred_revenue: Option<f64>,
    /// Commercial paper and term debt (from fiscal 2013; none before).
    pub commercial_paper: Option<f64>,
    pub term_debt: Option<f64>,

    pub non_current_term_debt: Option<f64>,
    /// Deferred revenue, non-current (fiscal 2008-18).
    pub deferred_revenue_non_current: Option<f64>,
    pub other_non_current_liabilities: f64,

    pub common_stock_and_additional_paid_in_capital: f64,
    pub retained_earnings: f64,
    pub accumulated_other_comprehensive_income: f64,
    /// Deferred stock compensation, a contra-equity line (to fiscal 2005).
    pub deferred_stock_compensation: Option<f64>,
}

impl Statement for BalanceSheet {
    fn ticker(&self) -> Ticker {
        Ticker::new("AAPL")
    }
    fn period(&self) -> Period {
        Period::PointInTime
    }
}

impl BS for BalanceSheet {
    fn total_assets(&self) -> f64 {
        self.total_current_assets() + self.total_non_current_assets()
    }
    fn total_liabilities(&self) -> f64 {
        self.total_current_liabilities() + self.total_non_current_liabilities()
    }
}

impl CBS for BalanceSheet {
    fn total_current_assets(&self) -> f64 {
        self.cash_and_cash_equivalents
            + self.marketable_securities
            + self.accounts_receivable_net
            + self.vendor_non_trade_receivables.unwrap_or(0.0)
            + self.inventories
            + self.deferred_tax_assets.unwrap_or(0.0)
            + self.other_current_assets
    }
    fn total_current_liabilities(&self) -> f64 {
        self.accounts_payable
            + self.other_current_liabilities
            + self.deferred_revenue.unwrap_or(0.0)
            + self.commercial_paper.unwrap_or(0.0)
            + self.term_debt.unwrap_or(0.0)
    }
}

impl BalanceSheet {
    pub fn total_non_current_assets(&self) -> f64 {
        self.non_current_marketable_securities.unwrap_or(0.0)
            + self.property_plant_and_equipment_net
            + self.goodwill.unwrap_or(0.0)
            + self.intangible_assets_net.unwrap_or(0.0)
            + self.other_non_current_assets
    }
    pub fn total_non_current_liabilities(&self) -> f64 {
        self.non_current_term_debt.unwrap_or(0.0) + self.deferred_revenue_non_current.unwrap_or(0.0) + self.other_non_current_liabilities
    }
    pub fn total_shareholders_equity(&self) -> f64 {
        self.common_stock_and_additional_paid_in_capital
            + self.retained_earnings
            + self.accumulated_other_comprehensive_income
            + self.deferred_stock_compensation.unwrap_or(0.0)
    }
    /// The balance sheet's own identity: assets are claims, by creditors
    /// or shareholders. Zero when every line was read right.
    pub fn imbalance(&self) -> f64 {
        self.total_assets() - self.total_liabilities() - self.total_shareholders_equity()
    }
}

pub struct IncomeStatement {
    pub date: NaiveDate,
    pub p: Period,

    pub net_sales: f64,
    pub cost_of_sales: f64,

    pub research_and_development: f64,
    pub selling_general_and_administrative: f64,

    /// One line in Apple's statement: interest and dividend income, interest
    /// expense and the rest, net.
    pub other_income_expense_net: f64,

    pub provision_for_income_taxes: f64,

    /// Lines only some years' filings have (None where a filing hasn't):
    /// restructuring costs (to fiscal 2004), an operating expense; gains
    /// (losses) on non-current investments (fiscal 2003 and 2004), other
    /// income.
    pub restructuring_costs: Option<f64>,
    pub gains_on_non_current_investments: Option<f64>,
    /// Special charges (fiscal 2001-02): purchased in-process research and
    /// development, an executive's bonus (fiscal 2000's: the CEO's).
    pub purchased_in_process_research_and_development: Option<f64>,
    pub executive_bonus: Option<f64>,
    /// Fiscal 2001's: an unrealized loss on convertible securities (other
    /// income, negative), and an accounting change's cumulative effect, net
    /// of taxes (SFAS 133's).
    pub unrealized_loss_on_convertible_securities: Option<f64>,
    pub cumulative_effect_of_accounting_change: Option<f64>,
    /// Net income as printed, where read: the cumulative effect's sign is
    /// the printed net income's difference from the income before it (the
    /// effect's own figure is printed unsigned in fiscal 2003).
    pub filed_net_income: Option<f64>,
}

impl Statement for IncomeStatement {
    fn ticker(&self) -> Ticker {
        Ticker::new("AAPL")
    }
    fn period(&self) -> Period {
        self.p
    }
}

impl IS for IncomeStatement {
    fn income_before_income_tax(&self) -> f64 {
        self.operating_income() + self.other_income_expense_net + self.gains_on_non_current_investments.unwrap_or(0.0)
            + self.unrealized_loss_on_convertible_securities.unwrap_or(0.0)
    }
    fn net_income(&self) -> f64 {
        let before = self.income_before_income_tax() - self.provision_for_income_taxes;
        match (self.cumulative_effect_of_accounting_change, self.filed_net_income) {
            // The effect, signed as net income is less the income before it.
            (Some(effect), Some(filed)) => before + effect.abs() * (filed - before).signum(),
            (effect, _) => before + effect.unwrap_or(0.0),
        }
    }
}

impl OIS for IncomeStatement {
    /// Apple's "Operating income": gross profit less operating expenses.
    fn operating_income(&self) -> f64 {
        self.gross_profit() - self.total_operating_expenses()
    }
}

impl MIS for IncomeStatement {
    /// Apple calls it "gross margin", in dollars.
    fn gross_profit(&self) -> f64 {
        self.net_sales - self.cost_of_sales
    }
    fn total_operating_expenses(&self) -> f64 {
        self.research_and_development + self.selling_general_and_administrative + self.restructuring_costs.unwrap_or(0.0)
            + self.purchased_in_process_research_and_development.unwrap_or(0.0) + self.executive_bonus.unwrap_or(0.0)
    }
}

impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_cash_equivalents,
        // The current part; the non-current marketable securities have no
        // item of their own yet, and are in TotalNonCurrentAssets.
        MarketableSecurities => field marketable_securities,
        AccountsReceivableNet => field accounts_receivable_net,
        VendorNonTradeReceivables => option vendor_non_trade_receivables,
        Inventories => field inventories,
        OtherCurrentAssets => field other_current_assets,
        TotalCurrentAssets => method total_current_assets,
        PropertyAndEquipmentNet => field property_plant_and_equipment_net,
        IntangibleAssetsNet => option intangible_assets_net,
        OtherAssets => field other_non_current_assets,
        TotalNonCurrentAssets => method total_non_current_assets,
        TotalAssets => method total_assets,
        AccountsPayable => field accounts_payable,
        OtherCurrentLiabilities => field other_current_liabilities,
        DeferredRevenue => option deferred_revenue,
        CommercialPaper => option commercial_paper,
        ShortTermDebt => option term_debt,
        TotalCurrentLiabilities => method total_current_liabilities,
        LongTermDebt => option non_current_term_debt,
        OtherLongTermLiabilities => field other_non_current_liabilities,
        TotalNonCurrentLiabilities => method total_non_current_liabilities,
        TotalLiabilities => method total_liabilities,
        StockholdersEquity => method total_shareholders_equity,
    ]
}

impl_reported! {
    IncomeStatement,
    [
        Revenue => field net_sales,
        CostOfRevenue => field cost_of_sales,
        GrossProfit => method gross_profit,
        ResearchAndDevelopment => field research_and_development,
        SalesGeneralAndAdministrative => field selling_general_and_administrative,
        TotalOperatingExpenses => method total_operating_expenses,
        OperatingIncome => method operating_income,
        TotalOtherIncomeNet => field other_income_expense_net,
        IncomeBeforeIncomeTax => method income_before_income_tax,
        IncomeTaxExpense => field provision_for_income_taxes,
        NetIncome => method net_income,
    ]
}

impl_reported! {
    CashFlowStatement,
    [
        DepreciationAndAmoritization => field depreciation_and_amortization,
        StockBasedCompensationExpense => option share_based_compensation_expense,
        ChangeInInventories => field inventories,
        NetCashProvidedByOperatingActivities => field cash_generated_by_operating_activities,
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => field payments_for_acquisition_of_property_plant_and_equipment,
        NetCashUsedInInvestingActivities => field cash_from_investing_activities,
        PaymentsRelatedToRepurchasesOfCommonStock => option repurchases_of_common_stock,
        DividendsPaid => option payments_for_dividends_and_dividend_equivalents,
        NetCashUsedInFinancingActivities => field cash_from_financing_activities,
    ]
}

/// The balance sheet at March 28, 2026, from the 10-Q (dollars; the filing
/// states millions).
pub const Q2_2026_BALANCE_SHEET: BalanceSheet = BalanceSheet {
    date: NaiveDate::from_ymd_opt(2026, 3, 28).unwrap(),

    cash_and_cash_equivalents: 45_572_000_000.0,
    marketable_securities: 22_935_000_000.0,
    accounts_receivable_net: 30_339_000_000.0,
    vendor_non_trade_receivables: Some(23_172_000_000.0),
    inventories: 6_747_000_000.0,
    deferred_tax_assets: None,
    other_current_assets: 15_349_000_000.0,

    non_current_marketable_securities: Some(78_088_000_000.0),
    property_plant_and_equipment_net: 50_116_000_000.0,
    goodwill: None,
    intangible_assets_net: Some(21_334_000_000.0),
    other_non_current_assets: 77_430_000_000.0,

    accounts_payable: 57_349_000_000.0,
    other_current_liabilities: 57_654_000_000.0,
    deferred_revenue: Some(9_331_000_000.0),
    commercial_paper: Some(1_997_000_000.0),
    term_debt: Some(8_310_000_000.0),

    non_current_term_debt: Some(74_404_000_000.0),
    deferred_revenue_non_current: None,
    other_non_current_liabilities: 55_546_000_000.0,

    common_stock_and_additional_paid_in_capital: 99_507_000_000.0,
    retained_earnings: 12_359_000_000.0,
    accumulated_other_comprehensive_income: -5_375_000_000.0,
    deferred_stock_compensation: None,
};

/// The quarter ended March 28, 2026 (fiscal Q2), from the 10-Q.
pub const Q2_2026_INCOME_STATEMENT: IncomeStatement = IncomeStatement {
    date: NaiveDate::from_ymd_opt(2026, 3, 28).unwrap(),
    p: Period::ThreeMonths,

    net_sales: 111_184_000_000.0,
    cost_of_sales: 56_403_000_000.0,
    research_and_development: 11_419_000_000.0,
    selling_general_and_administrative: 7_477_000_000.0,
    other_income_expense_net: -52_000_000.0,
    provision_for_income_taxes: 6_255_000_000.0,
    restructuring_costs: None,
    gains_on_non_current_investments: None,
    purchased_in_process_research_and_development: None,
    executive_bonus: None,
    unrealized_loss_on_convertible_securities: None,
    cumulative_effect_of_accounting_change: None,
    filed_net_income: None,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The computed totals equal the 10-Q's printed ones.
    #[test]
    fn totals_match_the_filing() {
        let b = &Q2_2026_BALANCE_SHEET;
        assert_eq!(b.total_current_assets(), 144_114_000_000.0);
        assert_eq!(b.total_non_current_assets(), 226_968_000_000.0);
        assert_eq!(b.total_assets(), 371_082_000_000.0);
        assert_eq!(b.total_current_liabilities(), 134_641_000_000.0);
        assert_eq!(b.total_non_current_liabilities(), 129_950_000_000.0);
        assert_eq!(b.total_liabilities(), 264_591_000_000.0);
        assert_eq!(b.total_shareholders_equity(), 106_491_000_000.0);
        assert_eq!(b.imbalance(), 0.0);

        let i = &Q2_2026_INCOME_STATEMENT;
        assert_eq!(i.gross_profit(), 54_781_000_000.0);
        assert_eq!(i.total_operating_expenses(), 18_896_000_000.0);
        assert_eq!(i.operating_income(), 35_885_000_000.0);
        assert_eq!(i.income_before_income_tax(), 35_833_000_000.0);
        assert_eq!(i.net_income(), 29_578_000_000.0);
    }

}

use crate::Annual;
use crate::annual as year;

/// Fiscal 1991–2010 (years end on the last Saturday of September), from
/// Apple's first 10-K on EDGAR (fiscal 1994, whose statement of
/// shareholders' equity starts at September 1991) to the last before
/// rendered XBRL statements. Earlier years were filed on paper.
pub const BEFORE_XBRL: [Annual; 20] = [
    year(1991, 9, 27, 309.841, 1766.676, None, 118.386, "0000320193-94-000016"),
    year(1992, 9, 25, 530.373, 2187.370, Some(1766.676), 118.479, "0000320193-94-000016"),
    year(1993, 9, 24, 86.589, 2026.378, Some(2187.370), 116.147, "0000320193-94-000016"),
    year(1994, 9, 30, 310.178, 2383.301, Some(2026.378), 119.891418, "0000320193-94-000016"),
    year(1995, 9, 29, 424.0, 2901.0, Some(2383.0), 123.022624, "0000320193-95-000016"),
    year(1996, 9, 27, -816.0, 2058.0, Some(2901.0), 124.552511, "0000320193-96-000023"),
    year(1997, 9, 26, -1045.0, 1200.0, Some(2058.0), 127.993412, "0001047469-97-006960"),
    year(1998, 9, 25, 309.0, 1642.0, Some(1200.0), 135.319779, "0001047469-98-044981"),
    year(1999, 9, 25, 601.0, 3104.0, Some(1642.0), 161.158987, "0000912057-99-010244"),
    year(2000, 9, 30, 786.0, 4107.0, Some(3104.0), 335.881977, "0000912057-00-053623"),
    year(2001, 9, 29, -25.0, 3920.0, Some(4107.0), 351.722532, "0000912057-01-544436"),
    year(2002, 9, 28, 65.0, 4095.0, Some(3920.0), 359.135584, "0001047469-02-007674"),
    year(2003, 9, 27, 69.0, 4223.0, Some(4095.0), 367.734960, "0001047469-03-041604"),
    year(2004, 9, 25, 276.0, 5076.0, Some(4223.0), 402.057856, "0001047469-04-035975"),
    year(2005, 9, 24, 1335.0, 7466.0, Some(5076.0), 842.767948, "0001104659-05-058421"),
    year(2006, 9, 30, 1989.0, 9984.0, Some(7428.0), 859.273757, "0001104659-06-084288"),
    year(2007, 9, 29, 3496.0, 14532.0, Some(9984.0), 875.540274, "0001047469-07-009340"),
    year(2008, 9, 27, 4834.0, 21030.0, Some(14532.0), 888.935123, "0001193125-08-224958"),
    year(2009, 9, 26, 5704.0, 27832.0, Some(21030.0), 900.678473, "0001193125-09-214859"),
    year(2010, 9, 25, 14013.0, 47791.0, Some(31640.0), 917.307099, "0001193125-10-238044"),
];

/// Apple's consolidated statement of cash flows, each line as filed (from
/// its 10-Qs' and 10-Ks' text: companies/aapl/filed.rs), its sections'
/// totals with it, so that each filing's lines are checked against its own
/// totals. Lines only some years' filings show are Options.
pub struct CashFlowStatement {
    pub date: NaiveDate,
    pub p: Period,

    pub cash_cash_equivalents_and_restricted_cash_beginning_balances: f64,

    pub net_income: f64,
    pub depreciation_and_amortization: f64,
    /// From fiscal 2006 (before, no line).
    pub share_based_compensation_expense: Option<f64>,
    pub deferred_income_tax_expense_benefit: Option<f64>,
    pub loss_on_disposition_of_property_plant_and_equipment: Option<f64>,
    /// The tax benefit of equity awards beyond their expense: subtracted in
    /// the operating section and added in financing (fiscal 2006 to 2017).
    pub excess_tax_benefits_operating: Option<f64>,
    pub other_operating: Option<f64>,
    /// Lines of its first years (to about 2010), where filed: an accounting
    /// change's cumulative effect, non-cash restructuring, gains on
    /// investments sold (negative), fiscal 2001-02's in-process R&D and
    /// unrealized loss, the PowerSchool sale's gain (2007), a forward
    /// purchase agreement's gain, and the stock options' tax benefit (before
    /// fiscal 2006's excess tax benefits).
    pub cumulative_effect_of_accounting_change: Option<f64>,
    pub non_cash_restructuring: Option<f64>,
    pub gains_on_investments: Option<f64>,
    pub gains_on_non_current_investments: Option<f64>,
    pub purchased_in_process_research_and_development: Option<f64>,
    pub unrealized_loss_on_convertible_securities: Option<f64>,
    pub gain_on_sale_of_powerschool: Option<f64>,
    pub gain_on_forward_purchase_agreement: Option<f64>,
    pub tax_benefit_from_stock_options: Option<f64>,
    pub accounts_receivable_net: f64,
    pub inventories: f64,
    pub vendor_non_trade_receivables: Option<f64>,
    pub other_current_and_non_current_assets: f64,
    pub accounts_payable: f64,
    pub deferred_revenue: Option<f64>,
    pub other_current_and_non_current_liabilities: f64,
    pub cash_generated_by_operating_activities: f64,

    pub purchases_of_marketable_securities: f64,
    pub proceeds_from_maturities_of_marketable_securities: f64,
    pub proceeds_from_sales_of_marketable_securities: Option<f64>,
    pub payments_for_acquisition_of_property_plant_and_equipment: f64,
    pub payments_made_in_connection_with_business_acquisitions_net: Option<f64>,
    pub payments_for_acquisition_of_intangible_assets: Option<f64>,
    pub purchases_of_non_marketable_securities: Option<f64>,
    pub proceeds_from_non_marketable_securities: Option<f64>,
    /// Its first years' investing lines, where filed: long-term and
    /// non-current investments bought and sold, strategic investments,
    /// PowerSchool's proceeds (2007), property sold.
    pub purchases_of_long_term_investments: Option<f64>,
    pub proceeds_from_sales_of_long_term_investments: Option<f64>,
    pub payments_for_strategic_investments: Option<f64>,
    pub proceeds_from_sale_of_powerschool: Option<f64>,
    pub proceeds_from_sale_of_property_plant_and_equipment: Option<f64>,
    pub other_investing: Option<f64>,
    pub cash_from_investing_activities: f64,

    pub proceeds_from_issuance_of_common_stock: Option<f64>,
    pub excess_tax_benefits_financing: Option<f64>,
    /// Each where filed (dividends from fiscal 2012; none 1996-2012).
    pub payments_for_taxes_related_to_net_share_settlement_of_equity_awards: Option<f64>,
    pub payments_for_dividends_and_dividend_equivalents: Option<f64>,
    pub repurchases_of_common_stock: Option<f64>,
    pub proceeds_from_issuance_of_term_debt_net: Option<f64>,
    pub repayments_of_term_debt: Option<f64>,
    pub commercial_paper_net: Option<f64>,
    pub proceeds_from_repurchase_agreement: Option<f64>,
    pub other_financing: Option<f64>,
    pub cash_from_financing_activities: f64,
    /// The cash it prints at the period's end: what its lines, from its
    /// opening cash, come to (a test).
    pub filed_cash_end_of_period: f64,
}

impl Statement for CashFlowStatement {
    fn ticker(&self) -> Ticker {
        Ticker::new("AAPL")
    }
    fn period(&self) -> Period {
        self.p
    }
}

impl CashFlowStatement {
    /// The operating section's lines added up (against the total filed).
    pub fn operating_lines(&self) -> f64 {
        let first_years = [self.cumulative_effect_of_accounting_change, self.non_cash_restructuring, self.gains_on_investments, self.gains_on_non_current_investments,
            self.purchased_in_process_research_and_development, self.unrealized_loss_on_convertible_securities,
            self.gain_on_sale_of_powerschool, self.gain_on_forward_purchase_agreement, self.tax_benefit_from_stock_options];
        self.net_income + self.depreciation_and_amortization + self.share_based_compensation_expense.unwrap_or(0.0)
            + self.deferred_income_tax_expense_benefit.unwrap_or(0.0) + self.other_operating.unwrap_or(0.0)
            + first_years.iter().flatten().sum::<f64>()
            + self.loss_on_disposition_of_property_plant_and_equipment.unwrap_or(0.0)
            + self.excess_tax_benefits_operating.unwrap_or(0.0)
            + self.accounts_receivable_net + self.inventories + self.vendor_non_trade_receivables.unwrap_or(0.0)
            + self.other_current_and_non_current_assets + self.accounts_payable + self.deferred_revenue.unwrap_or(0.0)
            + self.other_current_and_non_current_liabilities
    }
    /// The investing section's lines added up.
    pub fn investing_lines(&self) -> f64 {
        self.purchases_of_marketable_securities + self.proceeds_from_maturities_of_marketable_securities
            + self.proceeds_from_sales_of_marketable_securities.unwrap_or(0.0) + self.payments_for_acquisition_of_property_plant_and_equipment
            + self.payments_made_in_connection_with_business_acquisitions_net.unwrap_or(0.0)
            + self.payments_for_acquisition_of_intangible_assets.unwrap_or(0.0)
            + self.purchases_of_non_marketable_securities.unwrap_or(0.0) + self.proceeds_from_non_marketable_securities.unwrap_or(0.0)
            + [self.purchases_of_long_term_investments, self.proceeds_from_sales_of_long_term_investments,
               self.payments_for_strategic_investments, self.proceeds_from_sale_of_powerschool,
               self.proceeds_from_sale_of_property_plant_and_equipment].iter().flatten().sum::<f64>()
            + self.other_investing.unwrap_or(0.0)
    }
    /// The financing section's lines added up.
    pub fn financing_lines(&self) -> f64 {
        self.proceeds_from_issuance_of_common_stock.unwrap_or(0.0) + self.excess_tax_benefits_financing.unwrap_or(0.0)
            + self.payments_for_taxes_related_to_net_share_settlement_of_equity_awards.unwrap_or(0.0)
            + self.payments_for_dividends_and_dividend_equivalents.unwrap_or(0.0) + self.repurchases_of_common_stock.unwrap_or(0.0)
            + self.proceeds_from_issuance_of_term_debt_net.unwrap_or(0.0) + self.repayments_of_term_debt.unwrap_or(0.0)
            + self.commercial_paper_net.unwrap_or(0.0) + self.proceeds_from_repurchase_agreement.unwrap_or(0.0)
            + self.other_financing.unwrap_or(0.0)
    }
    /// Cash at the period's end, as the sections' filed totals add it to
    /// the opening cash.
    pub fn cash_at_end_of_period(&self) -> f64 {
        self.cash_cash_equivalents_and_restricted_cash_beginning_balances
            + self.cash_generated_by_operating_activities
            + self.cash_from_investing_activities
            + self.cash_from_financing_activities
    }
}

impl crate::CashFlowStatement for CashFlowStatement {
    fn net_cash_from_operating_activities(&self) -> f64 {
        self.cash_generated_by_operating_activities
    }
    fn net_cash_from_investing_activities(&self) -> f64 {
        self.cash_from_investing_activities
    }
    fn net_cash_from_financing_activities(&self) -> f64 {
        self.cash_from_financing_activities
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
        let (mut compared, mut off) = (0, Vec::new());
        for i in incomes {
            // The cash flows of the same filing: its date.
            let Some(c) = flows.iter().find(|c| c.date == i.date) else { continue };
            if i.p != c.p { continue }
            if (i.net_income() - c.net_income).abs() >= 1.0 {
                off.push(format!("{}: income statement {} against cash flows {}", i.date, i.net_income(), c.net_income));
            }
            compared += 1;
        }
        assert!(off.is_empty(), "{}", off.join("\n"));
        assert!(compared >= 10, "{compared} compared");
    }

    /// Each statement's sections, from its opening cash, come to the cash
    /// it prints at the period's end.
    #[test]
    fn each_cash_flow_statement_reaches_its_ending_cash() {
        let flows = filed::cash_flow_statements();
        assert!(flows.len() >= 30, "{}", flows.len());
        let off: Vec<String> = flows.iter().filter_map(|c| {
            let gap = c.cash_at_end_of_period() - c.filed_cash_end_of_period;
            (gap.abs() >= 1.0).then(|| format!("{} {:?}: the sections' end less the filed {gap}", c.date, c.p))
        }).collect();
        assert!(off.is_empty(), "{}", off.join("\n"));
    }

    /// Each filing's cash flow lines add up to its own sections' totals.
    #[test]
    fn each_cash_flow_statements_lines_add_up() {
        let mut off = Vec::new();
        for c in filed::cash_flow_statements() {
            for (section, lines, total) in [("operating", c.operating_lines(), c.cash_generated_by_operating_activities),
                                            ("investing", c.investing_lines(), c.cash_from_investing_activities),
                                            ("financing", c.financing_lines(), c.cash_from_financing_activities)] {
                if (lines - total).abs() >= 1.0 { off.push(format!("{} {section}: {lines} against {total}", c.date)) }
            }
        }
        assert!(off.is_empty(), "{}", off.join("\n"));
    }
}

#[cfg(test)]
mod balance_tests {
    /// Each balance sheet balances: its assets, as its fields add to them,
    /// are its liabilities and shareholders' equity, as theirs do.
    #[test]
    fn each_balance_sheet_balances() {
        use crate::item::Item;
        let sheets = super::filed::balance_sheets();
        assert!(sheets.len() >= 30, "{}", sheets.len());
        let mut off = Vec::new();
        for s in sheets {
            let items = s.reported();
            let get = |i: Item| items.iter().find(|r| r.item == i).map(|r| r.val).unwrap();
            let gap = get(Item::TotalAssets) - get(Item::TotalLiabilities) - get(Item::StockholdersEquity);
            if gap.abs() > 1.5e6 { off.push(format!("{}: assets less liabilities and equity {gap}", s.date)) }
        }
        assert!(off.is_empty(), "{}", off.join("\n"));
    }
}

/// Each 10-K's provision for income taxes by jurisdiction and kind
/// (tax_provision.spec): generated.
pub mod tax_provision;

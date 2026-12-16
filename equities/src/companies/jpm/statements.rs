//! JPMorgan Chase's statements as it presents them (filed.rs, from
//! income_statement.spec and balance_sheet.spec), each line as filed, in
//! dollars: a bank's, whose revenue is net interest income and fees, and
//! whose assets are what it lends and invests. Each is a
//! crate::breakdown::Breakdown: its revenue and its assets by kind, for
//! the asset manager's page.

use chrono::NaiveDate;

use crate::breakdown::{Axis, Breakdown, Line, Measure};
use crate::Period;

use super::filed;

/// Its consolidated statement of income over a period (a 10-Q's quarter,
/// a 10-K's year). Asset management fees were one line with commissions
/// to 2022, two since.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncomeStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub investment_banking_fees: f64,
    pub principal_transactions: f64,
    pub lending_and_deposit_related_fees: f64,
    pub asset_management_administration_and_commissions: Option<f64>,
    pub asset_management_fees: Option<f64>,
    pub commissions_and_other_fees: Option<f64>,
    /// Gains, or losses (negative), on its investment securities.
    pub investment_securities_gains: f64,
    pub mortgage_fees_and_related_income: f64,
    pub card_income: f64,
    pub other_income: f64,
    pub noninterest_revenue: f64,
    pub interest_income: f64,
    pub interest_expense: f64,
    pub net_interest_income: f64,
    pub total_net_revenue: f64,
    pub provision_for_credit_losses: f64,
    pub compensation_expense: f64,
    pub occupancy_expense: f64,
    pub technology_communications_and_equipment: f64,
    pub professional_and_outside_services: f64,
    pub marketing: f64,
    pub other_expense: f64,
    pub total_noninterest_expense: f64,
    pub income_before_income_tax_expense: f64,
    pub income_tax_expense: f64,
    pub net_income: f64,
}

impl IncomeStatement {
    /// Its asset management fees and commissions, as one figure (one line
    /// to 2022).
    pub fn asset_management_and_commissions(&self) -> f64 {
        self.asset_management_administration_and_commissions
            .unwrap_or(self.asset_management_fees.unwrap_or(0.0) + self.commissions_and_other_fees.unwrap_or(0.0))
    }
    /// Its noninterest revenue's lines, as they add to it.
    pub fn noninterest_lines(&self) -> f64 {
        self.investment_banking_fees + self.principal_transactions + self.lending_and_deposit_related_fees
            + self.asset_management_and_commissions() + self.investment_securities_gains
            + self.mortgage_fees_and_related_income + self.card_income + self.other_income
    }
    /// Its noninterest expense's lines, as they add to it.
    pub fn expense_lines(&self) -> f64 {
        self.compensation_expense + self.occupancy_expense + self.technology_communications_and_equipment
            + self.professional_and_outside_services + self.marketing + self.other_expense
    }
}

impl Breakdown for IncomeStatement {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by kind: what it earns on what it lends and holds, and
    /// what it charges and trades for.
    fn lines(&self) -> Vec<Line> {
        let line = |name, v| Line::new(Measure::Revenue, Axis::Kind, name, v);
        vec![
            line("Net interest income", self.net_interest_income),
            line("Trading (principal transactions)", self.principal_transactions),
            line("Investment banking fees", self.investment_banking_fees),
            line("Asset management and commissions", self.asset_management_and_commissions()),
            line("Card income", self.card_income),
            line("Lending and deposit fees", self.lending_and_deposit_related_fees),
            line("Mortgage fees", self.mortgage_fees_and_related_income),
            line("Investment securities gains", self.investment_securities_gains),
            line("Other income", self.other_income),
        ]
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Revenue && axis == Axis::Kind).then_some(self.total_net_revenue)
    }
}

/// Its consolidated balance sheet at a day. Investment securities are one
/// line to 2019; from 2020, available-for-sale and held-to-maturity, and
/// `investment_securities` their subtotal. What reduces a total (the
/// allowance for loan losses, treasury stock, the RSU trust's shares), as
/// filed, negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceSheet {
    pub date: NaiveDate,
    pub cash_and_due_from_banks: f64,
    pub deposits_with_banks: f64,
    pub federal_funds_sold_and_resale_agreements: f64,
    pub securities_borrowed: f64,
    pub trading_assets: f64,
    pub available_for_sale_securities: Option<f64>,
    pub held_to_maturity_securities: Option<f64>,
    pub investment_securities: f64,
    pub loans: f64,
    pub allowance_for_loan_losses: f64,
    pub loans_net: f64,
    pub accrued_interest_and_accounts_receivable: f64,
    pub premises_and_equipment: f64,
    pub goodwill_msrs_and_other_intangibles: f64,
    pub other_assets: f64,
    pub total_assets: f64,
    pub deposits: f64,
    pub federal_funds_purchased_and_repurchase_agreements: f64,
    pub short_term_borrowings: f64,
    pub trading_liabilities: f64,
    pub accounts_payable_and_other_liabilities: f64,
    pub beneficial_interests_issued_by_consolidated_vies: f64,
    pub long_term_debt: f64,
    pub total_liabilities: f64,
    pub preferred_stock: f64,
    pub common_stock: f64,
    pub additional_paid_in_capital: f64,
    pub retained_earnings: f64,
    pub accumulated_other_comprehensive_income: f64,
    pub shares_held_in_rsu_trust: Option<f64>,
    pub treasury_stock: f64,
    pub total_stockholders_equity: f64,
    pub total_liabilities_and_stockholders_equity: f64,
}

impl BalanceSheet {
    /// Its assets' lines, as they add to total assets.
    pub fn asset_lines(&self) -> f64 {
        self.cash_and_due_from_banks + self.deposits_with_banks + self.federal_funds_sold_and_resale_agreements
            + self.securities_borrowed + self.trading_assets + self.investment_securities + self.loans_net
            + self.accrued_interest_and_accounts_receivable + self.premises_and_equipment
            + self.goodwill_msrs_and_other_intangibles + self.other_assets
    }
    /// Its liabilities' lines, as they add to total liabilities.
    pub fn liability_lines(&self) -> f64 {
        self.deposits + self.federal_funds_purchased_and_repurchase_agreements + self.short_term_borrowings
            + self.trading_liabilities + self.accounts_payable_and_other_liabilities
            + self.beneficial_interests_issued_by_consolidated_vies + self.long_term_debt
    }
    /// Its equity's lines, as they add to total stockholders' equity.
    pub fn equity_lines(&self) -> f64 {
        self.preferred_stock + self.common_stock + self.additional_paid_in_capital + self.retained_earnings
            + self.accumulated_other_comprehensive_income + self.shares_held_in_rsu_trust.unwrap_or(0.0) + self.treasury_stock
    }
}

impl Breakdown for BalanceSheet {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    /// Its assets by kind: cash and what it holds at other banks; what it
    /// lends against securities (reverse repos, securities borrowed); its
    /// trading book; its investment securities; its loans, net; the rest.
    fn lines(&self) -> Vec<Line> {
        let line = |name, v| Line::new(Measure::Assets, Axis::Kind, name, v);
        vec![
            line("Loans, net", self.loans_net),
            line("Investment securities", self.investment_securities),
            line("Trading assets", self.trading_assets),
            line("Reverse repos and securities borrowed", self.federal_funds_sold_and_resale_agreements + self.securities_borrowed),
            line("Cash and deposits with banks", self.cash_and_due_from_banks + self.deposits_with_banks),
            line("Other", self.accrued_interest_and_accounts_receivable + self.premises_and_equipment
                + self.goodwill_msrs_and_other_intangibles + self.other_assets),
        ]
    }
    fn total(&self, measure: Measure, axis: Axis) -> Option<f64> {
        (measure == Measure::Assets && axis == Axis::Kind).then_some(self.total_assets)
    }
}

/// Its consolidated statement of cash flows over the year to date, each
/// line as filed: what uses cash negative. Held-to-maturity and
/// available-for-sale securities apart; First Republic's acquisition
/// (2023-24), the Visa share exchange (from 2024) and the Fed's money
/// market facility (2020), where filed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CashFlowStatement {
    pub date: NaiveDate,
    pub p: Period,
    pub net_income: f64,
    pub provision_for_credit_losses: f64,
    pub depreciation_and_amortization: f64,
    pub deferred_tax: f64,
    pub bargain_purchase_gain: Option<f64>,
    pub visa_share_exchange_gain: Option<f64>,
    pub other_adjustments: f64,
    pub originations_of_loans_held_for_sale: f64,
    pub proceeds_from_loans_held_for_sale: f64,
    pub trading_assets: f64,
    pub securities_borrowed: f64,
    pub accrued_interest_and_accounts_receivable: f64,
    pub other_assets: f64,
    pub trading_liabilities: f64,
    pub accounts_payable_and_other_liabilities: f64,
    pub other_operating_adjustments: f64,
    pub net_cash_from_operating_activities: f64,
    pub federal_funds_sold_and_resale_agreements: f64,
    pub held_to_maturity_paydowns_and_maturities: f64,
    pub held_to_maturity_purchases: f64,
    pub available_for_sale_paydowns_and_maturities: f64,
    pub available_for_sale_sales: f64,
    pub available_for_sale_purchases: f64,
    pub sales_of_loans_held_for_investment: f64,
    pub other_changes_in_loans: f64,
    pub first_republic_acquisition: Option<f64>,
    pub money_market_facility_purchases: Option<f64>,
    pub all_other_investing: f64,
    pub net_cash_from_investing_activities: f64,
    pub deposits: f64,
    pub federal_funds_purchased_and_repurchase_agreements: f64,
    pub short_term_borrowings: f64,
    pub beneficial_interests_issued_by_consolidated_vies: f64,
    pub proceeds_from_long_term_borrowings: f64,
    pub payments_of_long_term_borrowings: f64,
    pub proceeds_from_preferred_stock: Option<f64>,
    pub redemption_of_preferred_stock: Option<f64>,
    pub treasury_stock_repurchased: f64,
    pub dividends_paid: f64,
    pub all_other_financing: f64,
    pub net_cash_from_financing_activities: f64,
    pub effect_of_exchange_rate_changes: f64,
    pub net_change_in_cash: f64,
    pub cash_at_beginning: f64,
    pub cash_at_end: f64,
}

impl CashFlowStatement {
    /// Its operating lines, as they add to net cash from operations.
    pub fn operating_lines(&self) -> f64 {
        self.net_income + self.provision_for_credit_losses + self.depreciation_and_amortization + self.deferred_tax
            + self.bargain_purchase_gain.unwrap_or(0.0) + self.visa_share_exchange_gain.unwrap_or(0.0) + self.other_adjustments
            + self.originations_of_loans_held_for_sale + self.proceeds_from_loans_held_for_sale + self.trading_assets
            + self.securities_borrowed + self.accrued_interest_and_accounts_receivable + self.other_assets
            + self.trading_liabilities + self.accounts_payable_and_other_liabilities + self.other_operating_adjustments
    }
    /// Its investing lines, as they add to net cash from investing.
    pub fn investing_lines(&self) -> f64 {
        self.federal_funds_sold_and_resale_agreements + self.held_to_maturity_paydowns_and_maturities
            + self.held_to_maturity_purchases + self.available_for_sale_paydowns_and_maturities + self.available_for_sale_sales
            + self.available_for_sale_purchases + self.sales_of_loans_held_for_investment + self.other_changes_in_loans
            + self.first_republic_acquisition.unwrap_or(0.0) + self.money_market_facility_purchases.unwrap_or(0.0)
            + self.all_other_investing
    }
    /// Its financing lines, as they add to net cash from financing.
    pub fn financing_lines(&self) -> f64 {
        self.deposits + self.federal_funds_purchased_and_repurchase_agreements + self.short_term_borrowings
            + self.beneficial_interests_issued_by_consolidated_vies + self.proceeds_from_long_term_borrowings
            + self.payments_of_long_term_borrowings + self.proceeds_from_preferred_stock.unwrap_or(0.0)
            + self.redemption_of_preferred_stock.unwrap_or(0.0) + self.treasury_stock_repurchased + self.dividends_paid
            + self.all_other_financing
    }
}

/// Its revenue by kind, each quarter, and its assets by kind, each
/// quarter's end.
pub fn series() -> Vec<crate::breakdown::Series> {
    use crate::breakdown::series;
    let mut all = series(filed::income_statements());
    all.extend(series(filed::balance_sheets()));
    // Its bank's deposits by what the money stock counts (its Call Reports).
    all.extend(series(super::call_reports::deposits()));
    all
}

/// What of its bank's deposits M1 and M2 count, each quarter's end from
/// 1984, but June 1984's, unfiled (crate::banking): (date, M1's, M2's).
pub fn money_counted() -> Vec<(NaiveDate, f64, f64)> {
    super::call_reports::deposits().iter().filter_map(|d| Some((d.date, d.m1()?, d.m2()?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breakdown::gaps;

    /// Each income statement adds up: noninterest revenue's lines to it,
    /// interest income less expense to net interest income, the two to
    /// total net revenue, the expenses to theirs, and revenue less the
    /// provision, the expenses and tax to net income.
    #[test]
    fn each_income_statement_adds_up() {
        let all = filed::income_statements();
        assert!(all.len() >= 29, "{}", all.len());
        let near = |a: f64, b: f64| (a - b).abs() < 1.5e6;
        for s in all {
            assert!(near(s.noninterest_lines(), s.noninterest_revenue), "{}: {} against {}", s.date, s.noninterest_lines(), s.noninterest_revenue);
            assert!(near(s.interest_income - s.interest_expense, s.net_interest_income), "{}", s.date);
            assert!(near(s.noninterest_revenue + s.net_interest_income, s.total_net_revenue), "{}", s.date);
            assert!(near(s.expense_lines(), s.total_noninterest_expense), "{}: {} against {}", s.date, s.expense_lines(), s.total_noninterest_expense);
            assert!(near(s.total_net_revenue - s.provision_for_credit_losses - s.total_noninterest_expense, s.income_before_income_tax_expense), "{}", s.date);
            assert!(near(s.income_before_income_tax_expense - s.income_tax_expense, s.net_income), "{}", s.date);
        }
        assert!(gaps(all, 1.5e6).is_empty());
    }

    /// Each balance sheet adds up and balances, every quarter's end from
    /// 2018; from 2020, its investment securities are their two kinds'.
    #[test]
    fn each_balance_sheet_adds_up_and_balances() {
        let all = filed::balance_sheets();
        assert!(all.len() >= 32, "{}", all.len());
        let near = |a: f64, b: f64| (a - b).abs() < 1.5e6;
        for b in all {
            assert!(near(b.asset_lines(), b.total_assets), "{}: assets {} against {}", b.date, b.asset_lines(), b.total_assets);
            assert!(near(b.liability_lines(), b.total_liabilities), "{}: liabilities {} against {}", b.date, b.liability_lines(), b.total_liabilities);
            assert!(near(b.equity_lines(), b.total_stockholders_equity), "{}: equity {} against {}", b.date, b.equity_lines(), b.total_stockholders_equity);
            assert!(near(b.total_liabilities + b.total_stockholders_equity, b.total_assets), "{}", b.date);
            assert!(near(b.loans + b.allowance_for_loan_losses, b.loans_net), "{}", b.date);
            if let (Some(afs), Some(htm)) = (b.available_for_sale_securities, b.held_to_maturity_securities) {
                assert!(near(afs + htm, b.investment_securities), "{}", b.date);
            }
        }
        assert!(gaps(all, 1.5e6).is_empty());
        for w in all.windows(2) {
            let days = (w[1].date - w[0].date).num_days();
            assert!((89..=92).contains(&days), "{} then {}", w[0].date, w[1].date);
        }
    }

    /// Each cash flow statement adds up: each section's lines to its net
    /// cash, the three and exchange rates' effect to the net change, and
    /// the cash at the period's start and that change to its end; and its
    /// net income is the year to date's.
    #[test]
    fn each_cash_flow_statement_adds_up() {
        let all = filed::cash_flow_statements();
        assert!(all.len() >= 32, "{}", all.len());
        let near = |a: f64, b: f64| (a - b).abs() < 1.5e6;
        for c in all {
            assert!(near(c.operating_lines(), c.net_cash_from_operating_activities), "{}: operating {} against {}", c.date, c.operating_lines(), c.net_cash_from_operating_activities);
            assert!(near(c.investing_lines(), c.net_cash_from_investing_activities), "{}: investing {} against {}", c.date, c.investing_lines(), c.net_cash_from_investing_activities);
            assert!(near(c.financing_lines(), c.net_cash_from_financing_activities), "{}: financing {} against {}", c.date, c.financing_lines(), c.net_cash_from_financing_activities);
            let change = c.net_cash_from_operating_activities + c.net_cash_from_investing_activities
                + c.net_cash_from_financing_activities + c.effect_of_exchange_rate_changes;
            assert!(near(change, c.net_change_in_cash), "{}: change {change} against {}", c.date, c.net_change_in_cash);
            assert!(near(c.cash_at_beginning + c.net_change_in_cash, c.cash_at_end), "{}", c.date);
        }
        // A 10-K's and a first quarter's net income are the income
        // statement's (the cash flows' other periods are years to date).
        let statements = filed::income_statements();
        let mut compared = 0;
        for c in all.iter().filter(|c| matches!(c.p, Period::ThreeMonths | Period::TwelveMonths)) {
            let Some(s) = statements.iter().find(|s| s.date == c.date && s.p == c.p) else { continue };
            assert!(near(c.net_income, s.net_income), "{}: {} against {}", c.date, c.net_income, s.net_income);
            compared += 1;
        }
        assert!(compared >= 10, "{compared}");
    }

    /// Its charts: what it holds, its deposits by what the money stock
    /// counts, then what it earns (assets, deposits, revenue, by kind);
    /// loans, savings and net interest income the largest; and what M1 and
    /// M2 count of its deposits, from 1984.
    #[test]
    fn its_panels() {
        let panels = crate::breakdown::panels(&series());
        let titles: Vec<String> = panels.iter().map(|p| p.title()).collect();
        assert_eq!(titles, ["assets by kind, each quarter", "deposits by kind, each quarter", "revenue by kind, each quarter"]);
        assert_eq!(panels[0].lines[0].name, "Loans, net");
        assert_eq!(panels[1].lines[0].name, "M1: savings and money market");
        assert_eq!(panels[2].lines[0].name, "Net interest income");
        let counted = money_counted();
        assert_eq!(counted[0].0, NaiveDate::from_ymd_opt(1984, 3, 31).unwrap());
        assert!(counted.len() >= 170);
    }
}

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("JPM") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("JPM") }
    fn period(&self) -> Period { Period::PointInTime }
}

crate::impl_reported! {
    IncomeStatement,
    [
        Revenue => field total_net_revenue,
        InterestIncome => field interest_income,
        InterestExpense => field interest_expense,
        NetInterestIncome => field net_interest_income,
        IncomeBeforeIncomeTax => field income_before_income_tax_expense,
        IncomeTaxExpense => field income_tax_expense,
        NetIncome => field net_income,
    ]
}

crate::impl_reported! {
    BalanceSheet,
    [
        CashAndCashEquivalents => field cash_and_due_from_banks,
        LongTermDebt => field long_term_debt,
        TotalAssets => field total_assets,
        TotalLiabilities => field total_liabilities,
        StockholdersEquity => field total_stockholders_equity,
    ]
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("JPM") }
    fn period(&self) -> Period { self.p }
}

crate::impl_reported! {
    CashFlowStatement,
    [
        DepreciationAndAmoritization => field depreciation_and_amortization,
        NetCashProvidedByOperatingActivities => field net_cash_from_operating_activities,
        NetCashUsedInInvestingActivities => field net_cash_from_investing_activities,
        PaymentsRelatedToRepurchasesOfCommonStock => field treasury_stock_repurchased,
        DividendsPaid => field dividends_paid,
        NetCashUsedInFinancingActivities => field net_cash_from_financing_activities,
        ChangeInCashAndCashEquivalents => field net_change_in_cash,
    ]
}

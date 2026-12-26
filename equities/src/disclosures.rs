//! The disclosures beside the three statements (the notes to them, as
//! filings title them: "Note 5: Inventories") that companies file alike,
//! typed after the us-gaap elements that report their lines. Each
//! company's spec fills them from its filings (companies/<ticker>/
//! <disclosure>.spec, by perl/literals.pl). What a company files of its
//! own is its own module's types (NVIDIA's accrued liabilities by kind,
//! its companies::nvda::disclosures), or its schedules (crate::schedule)
//! until it has them.

use chrono::NaiveDate;

/// Inventories by stage, at a day, as filed (in dollars).
#[derive(Clone, Debug, PartialEq)]
pub struct Inventories {
    pub date: NaiveDate,
    /// us-gaap's InventoryRawMaterialsNetOfReserves.
    pub raw_materials: f64,
    /// InventoryWorkInProcessNetOfReserves.
    pub work_in_process: f64,
    /// InventoryFinishedGoodsNetOfReserves.
    pub finished_goods: f64,
    /// Parts kept to service what's sold, where a company shows them apart
    /// (Tesla), us-gaap's InventoryPartsAndComponentsNetOfReserves.
    pub service_parts: Option<f64>,
    /// InventoryNet: the total the disclosure prints, which its stages add
    /// to and the balance sheet carries.
    pub total: f64,
}

impl Inventories {
    /// The stages' sum, as the lines add to it.
    pub fn stages(&self) -> f64 {
        self.raw_materials + self.work_in_process + self.finished_goods + self.service_parts.unwrap_or(0.0)
    }
}

/// The product warranty reserve's roll-forward over a period, as filed
/// (in dollars; what reduces it, negative).
#[derive(Clone, Debug, PartialEq)]
pub struct ProductWarranty {
    pub date: NaiveDate,
    pub period: crate::Period,
    /// us-gaap's StandardProductWarrantyAccrual, at the period's start.
    pub beginning: f64,
    /// StandardProductWarrantyAccrualIncreaseForWarrantiesIssued: the
    /// provision for warranties sold in the period.
    pub accruals: f64,
    /// StandardProductWarrantyAccrualDecreaseForPayments: costs incurred.
    pub payments: f64,
    /// StandardProductWarrantyAccrualPreexistingIncreaseDecrease: changes
    /// in the estimates for earlier warranties, where shown apart.
    pub changes_in_estimates: Option<f64>,
    /// Other changes, where shown: a reserve assumed in an acquisition
    /// (StandardProductWarrantyAccrualAdditionsFromBusinessAcquisition), a
    /// new accounting standard's adoption.
    pub other_changes: Option<f64>,
    /// StandardProductWarrantyAccrual, at the period's end.
    pub ending: f64,
}

impl ProductWarranty {
    /// The reserve at the period's end, as the lines add to it.
    pub fn rolled_forward(&self) -> f64 {
        self.beginning + self.accruals + self.payments + self.changes_in_estimates.unwrap_or(0.0) + self.other_changes.unwrap_or(0.0)
    }
}

/// Stock-based compensation over a period by the function it's charged
/// to, as filed (in dollars): us-gaap's AllocatedShareBasedCompensationExpense
/// on the IncomeStatementLocationAxis.
#[derive(Clone, Debug, PartialEq)]
pub struct StockBasedCompensation {
    pub date: NaiveDate,
    pub period: crate::Period,
    /// In cost of revenue (CostOfSalesMember).
    pub cost_of_revenue: f64,
    /// In research and development (ResearchAndDevelopmentExpenseMember).
    pub research_and_development: f64,
    /// In selling, general and administrative
    /// (SellingGeneralAndAdministrativeExpenseMember).
    pub selling_general_and_administrative: f64,
    /// In restructuring and other charges, where shown apart.
    pub restructuring_and_other: Option<f64>,
    /// ShareBasedCompensation: the total the disclosure prints.
    pub total: f64,
}

impl StockBasedCompensation {
    /// The functions' sum, as the lines add to it.
    pub fn by_function(&self) -> f64 {
        self.cost_of_revenue + self.research_and_development + self.selling_general_and_administrative + self.restructuring_and_other.unwrap_or(0.0)
    }
}

/// Cash dividends declared per share over a period (a 10-Q's quarter, a
/// 10-K's year), as filed: per share as the shares were then, before any
/// later split (us-gaap's CommonStockDividendsPerShareDeclared).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DividendsPerShare {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub per_share: f64,
}

/// Each filing's dividends per share, one per filing, oldest first: of
/// two readings of one filing (two layouts, the figure in a row's cells
/// and in its label), the first's.
pub fn dividends_per_share(readings: &[&[DividendsPerShare]]) -> Vec<DividendsPerShare> {
    let mut by_day: std::collections::BTreeMap<NaiveDate, DividendsPerShare> = Default::default();
    for all in readings {
        for d in *all { by_day.entry(d.date).or_insert(*d); }
    }
    by_day.into_values().collect()
}

/// Deferred revenue's roll-forward over a period (the year to date), as
/// filed: us-gaap's ContractWithCustomerLiability at its start and end,
/// what was deferred and what was recognized (negative) between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeferredRevenue {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub beginning: f64,
    /// Deferred in the period: ContractWithCustomerLiabilityAdditions (in
    /// us-gaap's extension taxonomies; the base has no element).
    pub additions: f64,
    /// ContractWithCustomerLiabilityRevenueRecognized, negative.
    pub recognized: f64,
    pub ending: f64,
}

impl DeferredRevenue {
    /// The balance at the period's end, as the lines add to it.
    pub fn rolled_forward(&self) -> f64 {
        self.beginning + self.additions + self.recognized
    }
}

/// Share-based compensation over a period and the income tax benefit it
/// brings, as filed (dollars): us-gaap's ShareBasedCompensation and
/// EmployeeServiceShareBasedCompensationTaxBenefitFromCompensationExpense,
/// the benefit negative (it reduces the tax).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShareBasedCompensationTax {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub expense: f64,
    pub income_tax_benefit: f64,
}

impl ShareBasedCompensationTax {
    /// The expense after its tax benefit.
    pub fn after_tax(&self) -> f64 { self.expense + self.income_tax_benefit }
}

/// The provision for income taxes over a period and the effective rate it
/// makes, as filed: us-gaap's IncomeTaxExpenseBenefit (dollars) and
/// EffectiveIncomeTaxRateContinuingOperations, here in percent as printed
/// (16 is 16%).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectiveTaxRate {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub provision: f64,
    pub rate_percent: f64,
}

/// Cash, cash equivalents and marketable securities at a day, as a
/// liquidity table prints them (dollars): us-gaap's
/// CashAndCashEquivalentsAtCarryingValue, MarketableSecuritiesCurrent and
/// their sum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CashAndMarketableSecurities {
    pub date: NaiveDate,
    pub cash_and_cash_equivalents: f64,
    pub marketable_securities: f64,
    pub total: f64,
}

/// Earnings per share over a period and the weighted shares behind them,
/// as the income statement's last lines print them (a 10-Q's quarter, a
/// 10-K's year): us-gaap's EarningsPerShareBasic and ...Diluted (dollars,
/// per share as the shares were then, before any later split) and
/// WeightedAverageNumberOfSharesOutstandingBasic and
/// WeightedAverageNumberOfDilutedSharesOutstanding (shares).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarningsPerShare {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub basic: f64,
    pub diluted: f64,
    pub basic_shares: f64,
    pub diluted_shares: f64,
}

impl EarningsPerShare {
    /// The dilution: diluted shares over basic, at least 1 where earnings
    /// are positive (a loss isn't diluted).
    pub fn dilution(&self) -> f64 { self.diluted_shares / self.basic_shares }
}

/// A company's notes outstanding at a day, as filed: each note's label
/// ("3.20% Notes Due 2026") and carrying amount, and their net carrying
/// amount (the debt the balance sheet carries, its discounts and issuance
/// costs netted).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebtNotes {
    pub date: NaiveDate,
    pub notes: &'static [(&'static str, f64)],
    /// Unamortized discounts and issuance costs, where shown (negative).
    pub unamortized_discount_and_issuance_costs: Option<f64>,
    pub net_carrying_amount: Option<f64>,
}

/// One note: its coupon (percent a year) and the year it's due.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub rate: f64,
    pub due: i32,
    pub carrying_amount: f64,
}

impl DebtNotes {
    /// Each note, its label read: "3.20% Notes Due 2026" is 3.20 percent
    /// due 2026, "1.00% Convertible Senior Notes Due 2018" 1.00 due 2018 (a
    /// label that isn't so, left out).
    pub fn each(&self) -> Vec<Note> {
        self.notes.iter().filter_map(|&(label, carrying_amount)| {
            let (rate, rest) = label.split_once('%')?;
            let due = rest.rsplit_once("Due")?.1.trim().parse().ok()?;
            Some(Note { rate: rate.trim().parse().ok()?, due, carrying_amount })
        }).collect()
    }
    /// The notes' carrying amounts and the discounts and costs netted, as
    /// they add to the net carrying amount.
    pub fn netted(&self) -> f64 {
        self.notes.iter().map(|(_, v)| v).sum::<f64>() + self.unamortized_discount_and_issuance_costs.unwrap_or(0.0)
    }
}

/// What comes due, year by year, at a day, as a maturity table prints it:
/// a lease's payments (us-gaap's LesseeOperatingLeaseLiabilityPaymentsDue
/// ...), a debt's principal, an intangible's amortization to come. Each
/// row's label as filed ("Remainder of 2027", "2028", "2032 and
/// thereafter") and amount, then their total; a lease's table goes on to
/// the interest its payments include and their present value (the
/// liability the balance sheet carries).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaturityLadder {
    pub date: NaiveDate,
    pub years: &'static [(&'static str, f64)],
    pub total: f64,
    /// The interest in the payments ("Less imputed interest"), as printed:
    /// positive, or negative where in parentheses (Apple's).
    pub imputed_interest: Option<f64>,
    /// Their present value ("Present value of net future minimum lease
    /// payments").
    pub present_value: Option<f64>,
}

/// A row of a ladder, its label read: the fiscal year it's in, whether
/// it's a part year ("Remainder of 2027") or the rest ("2032 and
/// thereafter", "Thereafter").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rung {
    pub year: Option<i32>,
    pub remainder: bool,
    pub thereafter: bool,
    pub amount: f64,
}

impl MaturityLadder {
    /// Its rows' sum, as they add to its total.
    pub fn sum(&self) -> f64 { self.years.iter().map(|(_, v)| v).sum() }
    /// Whether its rows add to its total, to the rounding of a table
    /// printed in millions (a million a row).
    pub fn adds_up(&self) -> bool { (self.sum() - self.total).abs() <= 1e6 * self.years.len().max(1) as f64 }
    /// Each row, its label read.
    pub fn rungs(&self) -> Vec<Rung> {
        self.years.iter().map(|&(label, amount)| {
            let l = label.to_lowercase();
            let year = l.split(|c: char| !c.is_ascii_digit()).find(|w| w.len() == 4).and_then(|w| w.parse().ok());
            // A part year: "Remainder of 2027", "2020 (excluding first half
            // of fiscal year 2020)", "2027 (the second half of fiscal year
            // 2027)".
            // "Nine months ending December 31, 2019" (Tesla's).
            Rung { year, remainder: l.contains("remainder") || l.contains('(') || l.contains("months end"), thereafter: l.contains("thereafter"), amount }
        }).collect()
    }
    /// The total less its imputed interest: what the present value should
    /// be, where both are printed.
    pub fn discounted(&self) -> Option<f64> { Some(self.total - self.imputed_interest?.abs()) }
}

/// Intangible assets at a day, as an intangibles note prints them: each
/// class's gross carrying amount, accumulated amortization (negative, as
/// printed in parentheses) and net carrying amount (us-gaap's
/// FiniteLivedIntangibleAssetsGross, ...AccumulatedAmortization, ...Net),
/// and their totals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Intangibles {
    pub date: NaiveDate,
    pub acquisition_related_gross: f64,
    pub acquisition_related_amortization: f64,
    pub acquisition_related_net: f64,
    pub patents_and_licensed_technology_gross: f64,
    pub patents_and_licensed_technology_amortization: f64,
    pub patents_and_licensed_technology_net: f64,
    pub gross: f64,
    pub amortization: f64,
    pub net: f64,
}

impl Intangibles {
    /// Whether each class's gross less its amortization is its net, and the
    /// classes add to the totals (to a table's rounding).
    pub fn adds_up(&self) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() <= 2e6;
        near(self.acquisition_related_gross + self.acquisition_related_amortization, self.acquisition_related_net)
            && near(self.patents_and_licensed_technology_gross + self.patents_and_licensed_technology_amortization, self.patents_and_licensed_technology_net)
            && near(self.acquisition_related_net + self.patents_and_licensed_technology_net, self.net)
            && near(self.gross + self.amortization, self.net)
    }
}

/// Cash, cash equivalents and marketable securities by type at a day, as a
/// fair value note prints them (Apple's): cash, then each security's
/// adjusted cost, unrealized gains and losses (negative), fair value, and
/// where the fair value sits (cash equivalents, current and non-current
/// marketable securities), each a list by the security's label as filed,
/// in the table's order; then the table's totals, cash included.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SecuritiesByType {
    pub date: NaiveDate,
    pub cash: f64,
    pub adjusted_cost: &'static [(&'static str, f64)],
    pub unrealized_gains: &'static [(&'static str, f64)],
    pub unrealized_losses: &'static [(&'static str, f64)],
    pub fair_value: &'static [(&'static str, f64)],
    pub in_cash_equivalents: &'static [(&'static str, f64)],
    pub in_current: &'static [(&'static str, f64)],
    pub in_non_current: &'static [(&'static str, f64)],
    pub total_adjusted_cost: f64,
    pub total_fair_value: f64,
    pub total_cash_and_cash_equivalents: f64,
    pub total_current: f64,
    pub total_non_current: f64,
}

impl SecuritiesByType {
    /// Whether it holds together: each security's cost and gains and losses
    /// come to its fair value, and its fair value to where it sits; cash and
    /// the securities to the totals (to a table's rounding, a million a row).
    pub fn adds_up(&self) -> bool {
        let n = self.fair_value.len();
        let near = |a: f64, b: f64| (a - b).abs() <= 1e6 * (n as f64 + 1.0);
        let col = |l: &[(&str, f64)], i: usize| l.get(i).map(|x| x.1).unwrap_or(0.0);
        let rows_ok = (0..n).all(|i| {
            (col(self.adjusted_cost, i) + col(self.unrealized_gains, i) + col(self.unrealized_losses, i) - col(self.fair_value, i)).abs() <= 1e6
                && (col(self.in_cash_equivalents, i) + col(self.in_current, i) + col(self.in_non_current, i) - col(self.fair_value, i)).abs() <= 1e6
        });
        let sum = |l: &[(&str, f64)]| l.iter().map(|x| x.1).sum::<f64>();
        rows_ok && [self.adjusted_cost, self.unrealized_gains, self.unrealized_losses, self.fair_value, self.in_cash_equivalents, self.in_current, self.in_non_current]
            .iter().all(|l| l.len() == n)
            && near(self.cash + sum(self.adjusted_cost), self.total_adjusted_cost)
            && near(self.cash + sum(self.fair_value), self.total_fair_value)
            && near(self.total_cash_and_cash_equivalents + self.total_current + self.total_non_current, self.total_fair_value)
    }
}

/// Gross margin over a period as a management's discussion prints it (a
/// 10-Q's quarter, a 10-K's year): net sales, cost of sales, gross margin
/// (dollars) and the gross margin percentage (as printed: 38.0 is 38.0%).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrossMargin {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub net_sales: f64,
    pub cost_of_sales: f64,
    pub gross_margin: f64,
    pub percent: f64,
}

/// Gross margin by kind as a management's discussion prints it since
/// products and services are apart (Apple from fiscal 2019): each kind's
/// dollars and the total.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrossMarginByKind {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub products: f64,
    pub services: f64,
    pub total: f64,
}

impl GrossMarginByKind {
    /// Whether the kinds add to the total.
    pub fn adds_up(&self) -> bool { (self.products + self.services - self.total).abs() <= 1.5e6 }
}

/// The same discussion's percentages: each kind's gross margin over its own
/// net sales, and the total's (as printed: 39.3 is 39.3%).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrossMarginPercentByKind {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub products: f64,
    pub services: f64,
    pub total: f64,
}

impl GrossMarginPercentByKind {
    /// Whether the total lies between the kinds, as a weighted mean must.
    pub fn plausible(&self) -> bool {
        let (lo, hi) = (self.products.min(self.services), self.products.max(self.services));
        self.total >= lo - 0.05 && self.total <= hi + 0.05
    }
}

/// The provision for income taxes over a year by jurisdiction and kind (the
/// income tax note's components): federal, state and foreign, each current
/// and deferred, as filed (a benefit negative); anything else the table
/// adds (NVIDIA's charge in lieu of taxes for stock option plans); the
/// total provision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaxProvision {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub federal_current: f64,
    pub federal_deferred: f64,
    pub state_current: f64,
    pub state_deferred: f64,
    pub foreign_current: f64,
    pub foreign_deferred: f64,
    pub other: f64,
    pub total: f64,
}

impl TaxProvision {
    pub fn current(&self) -> f64 { self.federal_current + self.state_current + self.foreign_current }
    pub fn deferred(&self) -> f64 { self.federal_deferred + self.state_deferred + self.foreign_deferred }
    /// Whether its parts come to its total, within a million a part (a
    /// table in millions rounds each).
    pub fn adds_up(&self) -> bool { (self.current() + self.deferred() + self.other - self.total).abs() <= 7e6 }
}

/// Stock options over a period (a note's roll forward): options outstanding
/// at its start, granted, exercised and cancelled (negative, as filed),
/// outstanding at its end, each with its weighted-average exercise price
/// per share (dollars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OptionRollForward {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub beginning: f64,
    pub granted: f64,
    pub exercised: f64,
    pub cancelled: f64,
    pub ending: f64,
    pub beginning_price: f64,
    pub granted_price: f64,
    pub exercised_price: f64,
    pub cancelled_price: f64,
    pub ending_price: f64,
}

impl OptionRollForward {
    /// Whether the start, the grants, the exercised and the cancelled (as
    /// filed, negative) come to the end, within two of the table's units (a
    /// thousand where its counts are in thousands).
    pub fn adds_up(&self) -> bool {
        let unit = if [self.beginning, self.granted, self.exercised, self.cancelled, self.ending].iter().all(|c| c % 1e3 == 0.0) { 1e3 } else { 1.0 };
        (self.beginning + self.granted + self.exercised + self.cancelled - self.ending).abs() <= 2.0 * unit + 1.0
    }
}

/// Stock awards over a period (restricted stock units, a note's roll
/// forward): the units outstanding at its start, granted, vested and
/// forfeited (negative, as filed), outstanding at its end, each with its
/// weighted-average grant-date fair value per unit (dollars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AwardRollForward {
    pub date: NaiveDate,
    pub period: crate::Period,
    pub beginning: f64,
    pub granted: f64,
    pub vested: f64,
    pub forfeited: f64,
    pub ending: f64,
    pub beginning_fair_value: f64,
    pub granted_fair_value: f64,
    pub vested_fair_value: f64,
    pub forfeited_fair_value: f64,
    pub ending_fair_value: f64,
}

impl AwardRollForward {
    /// The unit the table rounds its counts to: a million where every count
    /// is whole millions (NVIDIA's), a thousand where whole thousands
    /// (Apple's), else one.
    pub fn unit(&self) -> f64 {
        let counts = [self.beginning, self.granted, self.vested, self.forfeited, self.ending];
        if counts.iter().all(|c| c % 1e6 == 0.0) { 1e6 } else if counts.iter().all(|c| c % 1e3 == 0.0) { 1e3 } else { 1.0 }
    }
    /// Whether the start, the grants, the vested and the forfeited (as filed,
    /// negative) come to the end, within two of the table's units (each
    /// figure rounded on its own).
    pub fn adds_up(&self) -> bool { (self.beginning + self.granted + self.vested + self.forfeited - self.ending).abs() <= 2.0 * self.unit() + 1.0 }
    /// Whether the values do too, units times fair value: within 0.5%, plus
    /// what two units' rounding of the counts can move it.
    pub fn values_add_up(&self) -> bool {
        let v = |n: f64, p: f64| n * p;
        let end = v(self.ending, self.ending_fair_value);
        let sum = v(self.beginning, self.beginning_fair_value) + v(self.granted, self.granted_fair_value)
            + v(self.vested, self.vested_fair_value) + v(self.forfeited, self.forfeited_fair_value);
        let rounding = 2.0 * self.unit() * [self.beginning_fair_value, self.granted_fair_value, self.vested_fair_value, self.forfeited_fair_value].iter().fold(0.0_f64, |a, b| a.max(*b));
        end.abs() > 0.0 && (sum - end).abs() <= 0.005 * end.abs() + rounding
    }
}

impl GrossMargin {
    /// Whether net sales less cost of sales is the gross margin, and the
    /// percentage its share of net sales (to the tenth printed).
    pub fn adds_up(&self) -> bool {
        (self.net_sales - self.cost_of_sales - self.gross_margin).abs() <= 1.5e6
            && (100.0 * self.gross_margin / self.net_sales - self.percent).abs() <= 0.06
    }
}

/// Property, plant and equipment at a day, as a company's note breaks it
/// down: its categories are its own (each company's
/// companies::<ticker>::property), its totals us-gaap's.
pub trait PropertyAndEquipment {
    fn date(&self) -> NaiveDate;
    /// The categories' sum, as the note's lines add to it.
    fn categories(&self) -> f64;
    /// PropertyPlantAndEquipmentGross: what the categories come to.
    fn gross(&self) -> f64;
    /// AccumulatedDepreciationDepletionAndAmortizationPropertyPlantAndEquipment
    /// (negative, as printed in parentheses).
    fn accumulated_depreciation(&self) -> f64;
    /// PropertyPlantAndEquipmentNet: the balance sheet's.
    fn net(&self) -> f64;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each filing's earnings per share against its own net income: the
    /// diluted figure times the diluted shares is the net income, to the
    /// cent's rounding (Tesla's to the income attributable to common
    /// stockholders: the noncontrolling interests' share apart). A share
    /// count read a thousand times off would miss by far more.
    #[test]
    fn earnings_per_share_tie_to_net_income() {
        use crate::companies::{aapl, nvda, tsla};
        type Eps = &'static [EarningsPerShare];
        let all: [(&str, Eps, Vec<crate::item::Reported>); 3] = [
            ("AAPL", aapl::earnings_per_share::earnings_per_share(), aapl::filed_reported()),
            ("NVDA", nvda::earnings_per_share::earnings_per_share(), nvda::filed_reported()),
            ("TSLA", tsla::earnings_per_share::earnings_per_share(), tsla::filed_reported()),
        ];
        for (ticker, eps, reported) in all {
            assert!(eps.len() >= 25, "{ticker}: {} filings", eps.len());
            let (mut tied, mut compared) = (0, 0);
            for e in eps {
                let Some(ni) = reported.iter().find(|r| r.item == crate::item::Item::NetIncome && r.date == e.date && r.p == e.period) else { continue };
                compared += 1;
                let implied = ni.val / e.diluted_shares;
                if (implied - e.diluted).abs() <= 0.011_f64.max(0.03 * e.diluted.abs()) { tied += 1 }
            }
            assert!(compared >= 20 && tied as f64 >= 0.9 * compared as f64, "{ticker}: {tied} of {compared} tie");
        }
    }

    /// Apple's share-based compensation as its note states it: fiscal
    /// 2026's $13,789 million and its $3,917 million tax benefit; and each
    /// year's the same figure the cash flow statement adds back.
    #[test]
    fn apples_share_based_compensation() {
        use crate::companies::aapl;
        let all = aapl::share_based_compensation::share_based_compensation();
        assert!(all.len() >= 30);
        let y = all.iter().find(|s| s.date == NaiveDate::from_ymd_opt(2026, 9, 26).unwrap() && s.period == crate::Period::TwelveMonths).unwrap();
        assert_eq!((y.expense, y.income_tax_benefit, y.after_tax()), (13_789e6, -3_917e6, 9_872e6));
        assert!(all.iter().all(|s| s.income_tax_benefit < 0.0 && s.income_tax_benefit.abs() < s.expense));
        let mut years = 0;
        for s in all.iter().filter(|s| s.period == crate::Period::TwelveMonths) {
            let Some(c) = aapl::filed::cash_flow_statements().iter().find(|c| c.date == s.date && c.p == s.period) else { continue };
            assert_eq!(c.share_based_compensation_expense, Some(s.expense), "{}", s.date);
            years += 1;
        }
        assert!(years >= 5, "{years} years compared");
    }

    /// Tesla's provision and effective rate as its results of operations
    /// state them: the third quarter of 2026's $152 million at 16%; each
    /// filing's provision the income statement's own.
    #[test]
    fn teslas_effective_tax_rate() {
        use crate::companies::tsla;
        let all = tsla::effective_tax_rate::effective_tax_rate();
        assert!(all.len() >= 25);
        let q = all.iter().find(|r| r.date == NaiveDate::from_ymd_opt(2026, 9, 30).unwrap() && r.period == crate::Period::ThreeMonths).unwrap();
        assert_eq!((q.provision, q.rate_percent), (152e6, 16.0));
        let mut compared = 0;
        for r in all {
            let Some(i) = tsla::filed::income_statements().iter().find(|i| i.date == r.date && i.period == r.period) else { continue };
            if let Some(p) = i.provision_for_income_taxes { assert_eq!(p, r.provision, "{}", r.date); compared += 1 }
        }
        assert!(compared >= 20, "{compared} compared");
    }

    /// NVIDIA's liquidity table: its lines add to its total every day, its
    /// cash and securities are the balance sheet's own, and fiscal 2026's
    /// end as filed ($10,605 + $51,951 = $62,556 million).
    #[test]
    fn nvidias_liquidity() {
        use crate::companies::nvda;
        let all = nvda::liquidity::liquidity();
        assert!(all.len() >= 40);
        for l in all { assert!((l.cash_and_cash_equivalents + l.marketable_securities - l.total).abs() < 1.5e6, "{}", l.date) }
        let y = all.iter().find(|l| l.date == NaiveDate::from_ymd_opt(2026, 1, 25).unwrap()).unwrap();
        assert_eq!((y.cash_and_cash_equivalents, y.marketable_securities, y.total), (10_605e6, 51_951e6, 62_556e6));
        let (mut same, mut compared) = (0, 0);
        for l in all {
            let Some(b) = nvda::filed::balance_sheets().iter().find(|b| b.date == l.date) else { continue };
            compared += 1;
            if b.cash_and_cash_equivalents == l.cash_and_cash_equivalents && b.marketable_securities == l.marketable_securities { same += 1 }
        }
        assert!(compared >= 30 && same == compared, "{same} of {compared}");
    }

    /// NVIDIA's maturity ladders: every one adds to its total; a lease's
    /// total less its imputed interest is its present value; the third
    /// quarter of fiscal 2027's as filed (leases $8,433m, $2,091m interest,
    /// $6,342m present value; amortization $4,056m, $249m from 2032).
    #[test]
    fn nvidias_maturity_ladders() {
        use crate::companies::nvda::maturities::{amortization, lease_maturities};
        let (leases, amort) = (lease_maturities(), amortization());
        // Leases from fiscal 2008's 10-K (the old standard's "Future Minimum
        // Lease Obligations" to fiscal 2019, the total alone); amortization
        // from fiscal 2024 (before, stated in prose).
        assert!(leases.len() >= 40 && amort.len() >= 12, "{} {}", leases.len(), amort.len());
        for l in leases.iter().chain(amort) {
            assert!(l.adds_up(), "{}: {} vs {}", l.date, l.sum(), l.total);
            assert!(l.rungs().iter().all(|r| r.year.is_some() || r.thereafter), "{}", l.date);
        }
        // Since ASC 842 (fiscal 2020): the imputed interest and present
        // value, the total less the one the other.
        let since_842: Vec<_> = leases.iter().filter(|l| l.date >= NaiveDate::from_ymd_opt(2019, 4, 1).unwrap()).collect();
        assert!(since_842.len() >= 25);
        for l in since_842 {
            let (Some(pv), Some(d)) = (l.present_value, l.discounted()) else { panic!("{}", l.date) };
            assert!((pv - d).abs() < 1.5e6, "{}", l.date);
        }
        let day = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap();
        let l = leases.iter().find(|l| l.date == day).unwrap();
        assert_eq!((l.total, l.imputed_interest, l.present_value), (8_433e6, Some(2_091e6), Some(6_342e6)));
        assert!(l.rungs()[0].remainder && l.rungs()[0].year == Some(2027));
        let a = amort.iter().find(|l| l.date == day).unwrap();
        assert_eq!(a.total, 4_056e6);
        assert_eq!(a.rungs().last().map(|r| (r.year, r.thereafter, r.amount)), Some((Some(2032), true, 249e6)));
    }

    /// NVIDIA's intangibles: each class's gross less amortization is its
    /// net, the classes add to the totals, in every filing; the third
    /// quarter of fiscal 2027's as filed ($7,607m gross, ($3,551m), $4,056m
    /// net); and since fiscal 2024 the net is what the amortization ladder
    /// says is left to amortize.
    #[test]
    fn nvidias_intangibles() {
        use crate::companies::nvda;
        let all = nvda::intangibles::intangibles();
        assert!(all.len() >= 50, "{}", all.len());
        for i in all { assert!(i.adds_up(), "{}", i.date) }
        let day = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap();
        let i = all.iter().find(|i| i.date == day).unwrap();
        assert_eq!((i.gross, i.amortization, i.net), (7_607e6, -3_551e6, 4_056e6));
        let ladders = nvda::maturities::amortization();
        let mut compared = 0;
        for l in ladders {
            let Some(i) = all.iter().find(|i| i.date == l.date) else { continue };
            compared += 1;
            assert!((i.net - l.total).abs() <= 2e6, "{}: {} vs {}", l.date, i.net, l.total);
        }
        assert!(compared >= 10, "{compared}");
    }

    /// Apple's cash and securities by type hold together in nearly every
    /// filing (each security's cost, gains and losses to its fair value,
    /// its fair value to where it sits, the totals), and fiscal 2026's are
    /// as filed: cash $32,686m, cost $140,970m, fair value $136,935m, of
    /// which $36,305m cash and equivalents, $20,417m current, $80,213m
    /// non-current; Treasuries $18,907m at fair value.
    #[test]
    fn apples_securities_by_type() {
        use crate::companies::aapl;
        let all = aapl::securities::securities();
        assert!(all.len() >= 50, "{}", all.len());
        let ok = all.iter().filter(|s| s.adds_up()).count();
        assert!(ok * 100 >= all.len() * 95, "{ok} of {}: {:?}", all.len(), all.iter().filter(|s| !s.adds_up()).map(|s| s.date).collect::<Vec<_>>());
        let s = all.iter().find(|s| s.date == NaiveDate::from_ymd_opt(2026, 9, 26).unwrap()).unwrap();
        assert_eq!((s.cash, s.total_adjusted_cost, s.total_fair_value), (32_686e6, 140_970e6, 136_935e6));
        assert_eq!((s.total_cash_and_cash_equivalents, s.total_current, s.total_non_current), (36_305e6, 20_417e6, 80_213e6));
        assert_eq!(s.fair_value.iter().find(|x| x.0 == "U.S. Treasury securities").map(|x| x.1), Some(18_907e6));
    }

    /// Apple's gross margin tables: net sales less cost of sales is the
    /// margin and the percentage its share, in nearly every filing; the
    /// third quarter of fiscal 2016's ($42,358m, $26,252m, $16,106m, 38.0%)
    /// and fiscal 2018's ($265,595m, $163,756m, $101,839m, 38.3%) as filed.
    #[test]
    fn apples_gross_margin() {
        use crate::companies::aapl;
        let all = aapl::gross_margin::gross_margin();
        assert!(all.len() >= 60, "{}", all.len());
        let ok = all.iter().filter(|g| g.adds_up()).count();
        assert!(ok * 100 >= all.len() * 95, "{ok} of {}: {:?}", all.len(), all.iter().filter(|g| !g.adds_up()).map(|g| g.date).collect::<Vec<_>>());
        let at = |y, m, d| all.iter().find(|g| g.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        let q = at(2016, 6, 25);
        assert_eq!((q.period, q.net_sales, q.cost_of_sales, q.gross_margin, q.percent), (crate::Period::ThreeMonths, 42_358e6, 26_252e6, 16_106e6, 38.0));
        let y = at(2018, 9, 29);
        assert_eq!((y.period, y.net_sales, y.gross_margin, y.percent), (crate::Period::TwelveMonths, 265_595e6, 101_839e6, 38.3));
    }

    /// Apple's gross margin by kind from fiscal 2019: the kinds add to the
    /// total, the total percentage lies between the kinds', and fiscal 2026
    /// is as filed: products $139,659m (39.3%), services $93,943m (76.2%),
    /// total $233,602m (48.8%).
    #[test]
    fn apples_gross_margin_by_kind() {
        use crate::companies::aapl::gross_margin_by_kind as g;
        let dollars = g::gross_margin_by_kind();
        let percents = g::gross_margin_percent_by_kind();
        assert!(dollars.len() >= 30 && percents.len() >= 25, "{} {}", dollars.len(), percents.len());
        assert!(dollars.iter().all(|d| d.adds_up()), "{:?}", dollars.iter().filter(|d| !d.adds_up()).collect::<Vec<_>>());
        assert!(percents.iter().all(|p| p.plausible()), "{:?}", percents.iter().filter(|p| !p.plausible()).collect::<Vec<_>>());
        let day = NaiveDate::from_ymd_opt(2026, 9, 26).unwrap();
        let d = dollars.iter().find(|d| d.date == day).unwrap();
        assert_eq!((d.period, d.products, d.services, d.total), (crate::Period::TwelveMonths, 139_659e6, 93_943e6, 233_602e6));
        let p = percents.iter().find(|p| p.date == day).unwrap();
        assert_eq!((p.products, p.services, p.total), (39.3, 76.2, 48.8));
    }

    /// Apple's restricted stock units roll forward: start, grants, vested and
    /// forfeited come to the end (units and, within rounding, values), and
    /// fiscal 2026 is as filed: 151,574 thousand at $189.75, 75,538 granted
    /// at $260.81, (73,529) vested at $185.44, (11,178) forfeited at $215.25,
    /// 142,405 at $227.67.
    #[test]
    fn apples_awards() {
        let all = crate::companies::aapl::awards::awards();
        assert!(all.len() >= 55, "{}", all.len());
        let units = all.iter().filter(|a| a.adds_up()).count();
        assert!(units * 100 >= all.len() * 95, "{units} of {}: {:?}", all.len(), all.iter().filter(|a| !a.adds_up()).map(|a| a.date).collect::<Vec<_>>());
        let values = all.iter().filter(|a| a.values_add_up()).count();
        assert!(values * 100 >= all.len() * 90, "{values} of {}: {:?}", all.len(), all.iter().filter(|a| !a.values_add_up()).map(|a| a.date).collect::<Vec<_>>());
        let y = all.iter().find(|a| a.date == NaiveDate::from_ymd_opt(2026, 9, 26).unwrap()).unwrap();
        assert_eq!((y.period, y.beginning, y.granted, y.vested, y.forfeited, y.ending), (crate::Period::TwelveMonths, 151_574e3, 75_538e3, -73_529e3, -11_178e3, 142_405e3));
        assert_eq!((y.beginning_fair_value, y.granted_fair_value, y.vested_fair_value, y.forfeited_fair_value, y.ending_fair_value), (189.75, 260.81, 185.44, 215.25, 227.67));
    }

    /// NVIDIA's restricted stock units roll forward in every filing (in
    /// whole millions of shares since fiscal 2017, so within its rounding),
    /// across its three layouts; fiscal 2026 is as filed: 274 million at
    /// $44.75, 70 granted at $133.97, (146) vested at $39.14, (9) canceled
    /// and forfeited at $59.29, 189 at $81.51; and fiscal 2013, from the
    /// table beside the options in whole shares: 13,637,803 at $15.10,
    /// 8,135,658 granted, (5,691,623) vested, (922,611) canceled and
    /// forfeited, 15,159,227 at $14.46.
    #[test]
    fn nvidias_awards() {
        let all = crate::companies::nvda::rsus();
        assert!(all.len() >= 60, "{}", all.len());
        let fy13 = all.iter().find(|a| a.date == NaiveDate::from_ymd_opt(2013, 1, 27).unwrap()).unwrap();
        assert_eq!((fy13.beginning, fy13.granted, fy13.vested, fy13.forfeited, fy13.ending), (13_637_803.0, 8_135_658.0, -5_691_623.0, -922_611.0, 15_159_227.0));
        assert_eq!((fy13.beginning_fair_value, fy13.ending_fair_value), (15.10, 14.46));
        let bad: Vec<_> = all.iter().filter(|a| !a.adds_up()).map(|a| (a.date, a.beginning, a.granted, a.vested, a.forfeited, a.ending)).collect();
        assert!(bad.is_empty(), "{} of {}: {bad:?}", bad.len(), all.len());
        let y = all.iter().find(|a| a.date == NaiveDate::from_ymd_opt(2026, 1, 25).unwrap()).unwrap();
        assert_eq!((y.period, y.beginning, y.granted, y.vested, y.forfeited, y.ending), (crate::Period::TwelveMonths, 274e6, 70e6, -146e6, -9e6, 189e6));
        assert_eq!((y.beginning_fair_value, y.granted_fair_value, y.vested_fair_value, y.forfeited_fair_value, y.ending_fair_value), (44.75, 133.97, 39.14, 59.29, 81.51));
    }

    /// Apple's and Tesla's ladders add up, a lease's total less its
    /// interest is its present value, and the latest 10-Ks' are as filed:
    /// Apple's fiscal 2026 leases $17,129m (interest ($2,761m), liabilities
    /// $14,368m) and term debt principal $78,678m; Tesla's 2025 debt
    /// $8,177m, operating leases $7,714m ($1,371m, $6,343m), finance
    /// leases $246m ($23m, $223m).
    #[test]
    fn apple_and_tesla_maturity_ladders() {
        use crate::companies::{aapl, tsla};
        let sets = [("aapl leases", aapl::maturities::lease_maturities(), 8), ("aapl debt", aapl::maturities::debt_maturities(), 10),
                    ("tsla debt", tsla::maturities::debt_maturities(), 6), ("tsla operating", tsla::maturities::operating_lease_maturities(), 8),
                    ("tsla finance", tsla::maturities::finance_lease_maturities(), 8)];
        for (name, ladders, least) in sets {
            assert!(ladders.len() >= least, "{name}: {}", ladders.len());
            for l in ladders {
                assert!(l.adds_up(), "{name} {}: {} vs {}", l.date, l.sum(), l.total);
                if let (Some(pv), Some(d)) = (l.present_value, l.discounted()) { assert!((pv - d).abs() < 1.5e6, "{name} {}", l.date) }
            }
        }
        let at = |ls: &'static [MaturityLadder], y, m, d| ls.iter().find(|l| l.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        let l = at(aapl::maturities::lease_maturities(), 2026, 9, 26);
        assert_eq!((l.total, l.imputed_interest, l.present_value), (17_129e6, Some(-2_761e6), Some(14_368e6)));
        assert_eq!(at(aapl::maturities::debt_maturities(), 2026, 9, 26).total, 78_678e6);
        assert_eq!(at(tsla::maturities::debt_maturities(), 2025, 12, 31).total, 8_177e6);
        let o = at(tsla::maturities::operating_lease_maturities(), 2025, 12, 31);
        assert_eq!((o.total, o.imputed_interest, o.present_value), (7_714e6, Some(1_371e6), Some(6_343e6)));
        let f = at(tsla::maturities::finance_lease_maturities(), 2025, 12, 31);
        assert_eq!((f.total, f.imputed_interest, f.present_value), (246e6, Some(23e6), Some(223e6)));
    }

    /// The income tax provision's components, Apple's and NVIDIA's: most
    /// years' parts add up to the provision; Apple's fiscal 2026 and
    /// NVIDIA's fiscal 2016 as filed.
    #[test]
    fn tax_provisions() {
        use crate::companies::{aapl, nvda};
        for (name, all, least) in [("aapl", aapl::tax_provision::tax_provision(), 24), ("nvda", nvda::tax_provision::tax_provision(), 17)] {
            assert!(all.len() >= least, "{name}: {}", all.len());
            let adding = all.iter().filter(|t| t.adds_up()).count();
            assert!(adding * 10 >= all.len() * 9, "{name}: {adding} of {}", all.len());
        }
        let at = |ts: &'static [TaxProvision], y, m, d| *ts.iter().find(|t| t.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        // Apple's fiscal 2026, as filed (millions).
        let a = at(aapl::tax_provision::tax_provision(), 2026, 9, 26);
        assert_eq!((a.federal_current, a.federal_deferred, a.state_current, a.state_deferred, a.foreign_current, a.foreign_deferred, a.total),
                   (11_307e6, 594e6, 2_409e6, -36e6, 12_625e6, 163e6, 27_062e6));
        // NVIDIA's fiscal 2016: a federal current benefit, the charge in lieu
        // of taxes for its option plans.
        let n = at(nvda::tax_provision::tax_provision(), 2016, 1, 31);
        assert_eq!((n.federal_current, n.state_current, n.foreign_current, n.federal_deferred, n.other, n.total),
                   (-43e6, 1e6, 25e6, 134e6, 12e6, 129e6));
    }

    /// Apple's two untitled ladders, told apart by the table before each
    /// ("follows"): intangible assets' amortization, its total the net
    /// amortizable intangibles ($24,161m at fiscal 2026's end, as its
    /// intangible assets table states), and unconditional purchase
    /// obligations ($24,844m: $6,712m in fiscal 2027 … $527m thereafter);
    /// a 10-Q's first row the year's remainder ($4,754m of $33,182m at
    /// December 27, 2025).
    #[test]
    fn apple_untitled_ladders() {
        use crate::companies::aapl::maturities::{intangible_amortization, purchase_obligations};
        for (name, ladders, least) in [("intangibles", intangible_amortization(), 12), ("purchases", purchase_obligations(), 14)] {
            assert!(ladders.len() >= least, "{name}: {}", ladders.len());
            for l in ladders { assert!(l.adds_up(), "{name} {}: {} vs {}", l.date, l.sum(), l.total) }
        }
        let at = |ls: &'static [MaturityLadder], y, m, d| ls.iter().find(|l| l.date == NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap();
        assert_eq!(at(intangible_amortization(), 2026, 9, 26).total, 24_161e6);
        let p = at(purchase_obligations(), 2026, 9, 26);
        assert_eq!((p.total, p.years.first().map(|x| x.1), p.years.last().map(|x| x.1)), (24_844e6, Some(6_712e6), Some(527e6)));
        let q = at(purchase_obligations(), 2025, 12, 27);
        assert_eq!((q.total, q.years.first().map(|x| x.1)), (33_182e6, Some(4_754e6)));
        // The term debt ladder under a date (2013's) isn't one of them.
        assert!(purchase_obligations().iter().all(|l| l.total != 17_000e6));
    }

    /// The latest as filed: Apple's fiscal 2026 ($8.98 diluted on 14,720,306
    /// thousand shares), NVIDIA's third quarter of fiscal 2027 ($2.70 on
    /// 24,186 million), Tesla's third quarter of 2026 ($0.22 on 3,541
    /// million).
    #[test]
    fn earnings_per_share_as_filed() {
        use crate::companies::{aapl, nvda, tsla};
        let find = |eps: &'static [EarningsPerShare], y, m, d, p| *eps.iter().find(|e| e.date == NaiveDate::from_ymd_opt(y, m, d).unwrap() && e.period == p).unwrap();
        let a = find(aapl::earnings_per_share::earnings_per_share(), 2026, 9, 26, crate::Period::TwelveMonths);
        assert_eq!((a.basic, a.diluted, a.diluted_shares), (9.01, 8.98, 14_720_306_000.0));
        let n = find(nvda::earnings_per_share::earnings_per_share(), 2026, 10, 25, crate::Period::ThreeMonths);
        assert_eq!((n.basic, n.diluted, n.diluted_shares), (2.71, 2.70, 24_186_000_000.0));
        let t = find(tsla::earnings_per_share::earnings_per_share(), 2026, 9, 30, crate::Period::ThreeMonths);
        assert_eq!((t.basic, t.diluted, t.basic_shares, t.diluted_shares), (0.24, 0.22, 3_240_000_000.0, 3_541_000_000.0));
        assert!(t.dilution() > 1.09);
    }

    #[test]
    fn a_notes_label_read() {
        let n = DebtNotes { date: NaiveDate::MIN, notes: &[("3.20% Notes Due 2026", 1e9), ("0.584% Notes Due 2024", 1.25e9), ("Other", 1.0)],
                            unamortized_discount_and_issuance_costs: Some(-1.0), net_carrying_amount: None };
        assert_eq!(n.each(), vec![Note { rate: 3.2, due: 2026, carrying_amount: 1e9 }, Note { rate: 0.584, due: 2024, carrying_amount: 1.25e9 }]);
        assert_eq!(n.netted(), 2.25e9);
    }

    /// Each company's stock-based compensation: the functions add to the
    /// total.
    #[test]
    fn each_companys_stock_compensation_adds_up() {
        use crate::companies::{nvda, tsla};
        for (name, all) in [("TSLA", tsla::stock_compensation::stock_compensation()), ("NVDA", nvda::stock_compensation::stock_compensation())] {
            assert!(all.len() >= 40, "{name}: {}", all.len());
            for s in all {
                assert!((s.by_function() - s.total).abs() <= 2e6, "{name} {} {:?}: {} against {}", s.date, s.period, s.by_function(), s.total);
            }
        }
        // Where Tesla's disclosure and cash flows cover one period (a first
        // quarter, a 10-K's year), its total is the cash flows' line, but
        // in its 2013 10-K, which files three figures for the year: $86.9M
        // (the equity statement), $83.7M (the disclosure), $80.7M (the cash
        // flows), its text not saying why (amounts capitalized, likely).
        let flows = tsla::filed::cash_flow_statements();
        let mut compared = 0;
        for s in tsla::stock_compensation::stock_compensation() {
            if s.date == NaiveDate::from_ymd_opt(2013, 12, 31).unwrap() { continue }
            let Some(c) = flows.iter().find(|c| c.date == s.date && c.period == s.period) else { continue };
            assert!((c.stock_based_compensation - s.total).abs() <= 2e6, "TSLA {}: cash flows {} against {}", s.date, c.stock_based_compensation, s.total);
            compared += 1;
        }
        assert!(compared >= 30, "{compared}");
    }

    /// Each company's property and equipment: its categories add to its
    /// gross, its gross less depreciation is its net, and its net is the
    /// balance sheet's that day.
    #[test]
    fn each_companys_property_adds_up_and_is_the_balance_sheets() {
        use crate::companies::{aapl, nvda, tsla};
        fn check<P: PropertyAndEquipment>(name: &str, all: &[P], sheet: &dyn Fn(NaiveDate) -> Option<f64>) -> Vec<String> {
            let mut off = Vec::new();
            assert!(all.len() >= 20, "{name}: {}", all.len());
            for p in all {
                let d = p.date();
                if (p.categories() - p.gross()).abs() > 2e6 { off.push(format!("{name} {d}: categories {} against gross {}", p.categories(), p.gross())) }
                if (p.gross() + p.accumulated_depreciation() - p.net()).abs() > 2e6 { off.push(format!("{name} {d}: gross less depreciation {} against net {}", p.gross() + p.accumulated_depreciation(), p.net())) }
                if let Some(s) = sheet(d) {
                    if (s - p.net()).abs() > 1.5e6 { off.push(format!("{name} {d}: balance sheet {s} against {}", p.net())) }
                }
            }
            off
        }
        let mut off = check("AAPL", aapl::filed_property::property_and_equipment(),
            &|d| aapl::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.property_plant_and_equipment_net));
        off.extend(check("NVDA", nvda::filed_property::property_and_equipment(),
            &|d| nvda::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.property_and_equipment_net)));
        off.extend(check("TSLA", tsla::filed_property::property_and_equipment(),
            &|d| tsla::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.property_and_equipment_net)));
        assert!(off.is_empty(), "{}", off.join("\n"));
    }

    /// Each company's warranty reserve rolls forward: from its beginning,
    /// its lines come to its end.
    #[test]
    fn each_companys_warranty_rolls_forward() {
        use crate::companies::{aapl, nvda, tsla};
        for (name, all) in [("TSLA", tsla::warranty::warranties()), ("NVDA", nvda::warranty::warranties()), ("AAPL", aapl::warranty::warranties())] {
            assert!(all.len() >= 40, "{name}: {}", all.len());
            for w in all {
                assert!((w.rolled_forward() - w.ending).abs() <= 2e6, "{name} {} {:?}: {} against {}", w.date, w.period, w.rolled_forward(), w.ending);
            }
        }
    }

    /// Each company's inventories: the stages add to the total, and the
    /// total is the balance sheet's inventories that day.
    #[test]
    fn each_companys_inventories_add_up_and_are_the_balance_sheets() {
        let check = |name: &str, all: &[Inventories], sheet: &dyn Fn(NaiveDate) -> Option<f64>| {
            assert!(all.len() >= 40, "{name}: {}", all.len());
            for i in all {
                assert!((i.stages() - i.total).abs() <= 2e6, "{name} {}: stages {} against {}", i.date, i.stages(), i.total);
                if let Some(s) = sheet(i.date) {
                    assert!((s - i.total).abs() <= 1.5e6, "{name} {}: balance sheet {s} against {}", i.date, i.total);
                }
            }
        };
        use crate::companies::{nvda, tsla};
        check("TSLA", tsla::inventories::inventories(),
              &|d| tsla::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.inventories));
        check("NVDA", nvda::inventories::inventories(),
              &|d| nvda::filed::balance_sheets().iter().find(|s| s.date == d).map(|s| s.inventories));
    }
}

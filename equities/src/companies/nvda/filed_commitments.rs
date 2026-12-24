//! Every 10-Q's and 10-K's statements as filed, oldest first, read by
//! their XBRL elements from the filings' report pages by lib's
//! perl/elemental.pl: each statement's struct (a field per element,
//! named by the item of lib's it is, else by the element; a member's
//! line by the element and the member; an Option where a filing lacks
//! it), its items, and each filing's. Generated: regenerate rather
//! than edit.

use chrono::NaiveDate;

use crate::Period;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FutureCommitments {
    pub date: NaiveDate,
    pub other_commitments_future_minimum_payments_remainder_of_fiscal_year_supply_and_capacity_commitments: f64,
    pub other_commitment_due_in_next_twelve_months_supply_and_capacity_commitments: f64,
    pub other_commitment_due_in_second_year_supply_and_capacity_commitments: f64,
    pub other_commitment_due_in_third_year_supply_and_capacity_commitments: f64,
    pub other_commitment_due_in_fourth_year_supply_and_capacity_commitments: f64,
    pub other_commitment_to_be_paid_after_year_four_supply_and_capacity_commitments: f64,
    pub other_commitment_supply_and_capacity_commitments: f64,
    pub other_commitments_future_minimum_payments_remainder_of_fiscal_year_cloud_service_agreement_commitments: f64,
    pub other_commitment_due_in_next_twelve_months_cloud_service_agreement_commitments: f64,
    pub other_commitment_due_in_second_year_cloud_service_agreement_commitments: f64,
    pub other_commitment_due_in_third_year_cloud_service_agreement_commitments: f64,
    pub other_commitment_due_in_fourth_year_cloud_service_agreement_commitments: f64,
    pub other_commitment_to_be_paid_after_year_four_cloud_service_agreement_commitments: f64,
    pub other_commitment_cloud_service_agreement_commitments: f64,
    pub other_commitments_future_minimum_payments_remainder_of_fiscal_year_data_center_lease_not_yet_commenced: f64,
    pub other_commitment_due_in_next_twelve_months_data_center_lease_not_yet_commenced: f64,
    pub other_commitment_due_in_second_year_data_center_lease_not_yet_commenced: f64,
    pub other_commitment_due_in_third_year_data_center_lease_not_yet_commenced: f64,
    pub other_commitment_due_in_fourth_year_data_center_lease_not_yet_commenced: f64,
    pub other_commitment_to_be_paid_after_year_four_data_center_lease_not_yet_commenced: f64,
    pub other_commitment_data_center_lease_not_yet_commenced: f64,
    pub other_commitments_future_minimum_payments_remainder_of_fiscal_year_equity_investment_commitments: f64,
    pub other_commitment_due_in_next_twelve_months_equity_investment_commitments: f64,
    pub other_commitment_due_in_second_year_equity_investment_commitments: f64,
    pub other_commitment_due_in_third_year_equity_investment_commitments: f64,
    pub other_commitment_due_in_fourth_year_equity_investment_commitments: f64,
    pub other_commitment_to_be_paid_after_year_four_equity_investment_commitments: f64,
    pub other_commitment_equity_investment_commitments: f64,
    pub other_commitments_future_minimum_payments_remainder_of_fiscal_year_capital_expenditure_obligations: f64,
    pub other_commitment_due_in_next_twelve_months_capital_expenditure_obligations: f64,
    pub other_commitment_due_in_second_year_capital_expenditure_obligations: f64,
    pub other_commitment_due_in_third_year_capital_expenditure_obligations: f64,
    pub other_commitment_due_in_fourth_year_capital_expenditure_obligations: f64,
    pub other_commitment_to_be_paid_after_year_four_capital_expenditure_obligations: f64,
    pub other_commitment_capital_expenditure_obligations: f64,
    pub other_commitments_future_minimum_payments_remainder_of_fiscal_year_future_purchase_and_other_commitments: f64,
    pub other_commitment_due_in_next_twelve_months_future_purchase_and_other_commitments: f64,
    pub other_commitment_due_in_second_year_future_purchase_and_other_commitments: f64,
    pub other_commitment_due_in_third_year_future_purchase_and_other_commitments: f64,
    pub other_commitment_due_in_fourth_year_future_purchase_and_other_commitments: f64,
    pub other_commitment_to_be_paid_after_year_four_future_purchase_and_other_commitments: f64,
    pub other_commitment_future_purchase_and_other_commitments: f64,
}

crate::impl_reported! {
    FutureCommitments,
    [
    ]
}

impl crate::lines::Lines for FutureCommitments {
    fn date(&self) -> NaiveDate { self.date }
    fn period(&self) -> Period { Period::PointInTime }
    fn lines(&self) -> Vec<crate::lines::Line> {
        let mut v = Vec::new();
        crate::lines::push(&mut v, "OtherCommitmentsFutureMinimumPaymentsRemainderOfFiscalYear", Some("SupplyAndCapacityCommitments"), "Remainder of 2027", Option::<f64>::from(self.other_commitments_future_minimum_payments_remainder_of_fiscal_year_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInNextTwelveMonths", Some("SupplyAndCapacityCommitments"), "2028", Option::<f64>::from(self.other_commitment_due_in_next_twelve_months_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInSecondYear", Some("SupplyAndCapacityCommitments"), "2029", Option::<f64>::from(self.other_commitment_due_in_second_year_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInThirdYear", Some("SupplyAndCapacityCommitments"), "2030", Option::<f64>::from(self.other_commitment_due_in_third_year_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInFourthYear", Some("SupplyAndCapacityCommitments"), "2031", Option::<f64>::from(self.other_commitment_due_in_fourth_year_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "nvda:OtherCommitmentToBePaidAfterYearFour", Some("SupplyAndCapacityCommitments"), "2032 and thereafter", Option::<f64>::from(self.other_commitment_to_be_paid_after_year_four_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "OtherCommitment", Some("SupplyAndCapacityCommitments"), "Total", Option::<f64>::from(self.other_commitment_supply_and_capacity_commitments));
        crate::lines::push(&mut v, "OtherCommitmentsFutureMinimumPaymentsRemainderOfFiscalYear", Some("CloudServiceAgreementCommitments"), "Remainder of 2027", Option::<f64>::from(self.other_commitments_future_minimum_payments_remainder_of_fiscal_year_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInNextTwelveMonths", Some("CloudServiceAgreementCommitments"), "2028", Option::<f64>::from(self.other_commitment_due_in_next_twelve_months_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInSecondYear", Some("CloudServiceAgreementCommitments"), "2029", Option::<f64>::from(self.other_commitment_due_in_second_year_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInThirdYear", Some("CloudServiceAgreementCommitments"), "2030", Option::<f64>::from(self.other_commitment_due_in_third_year_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInFourthYear", Some("CloudServiceAgreementCommitments"), "2031", Option::<f64>::from(self.other_commitment_due_in_fourth_year_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "nvda:OtherCommitmentToBePaidAfterYearFour", Some("CloudServiceAgreementCommitments"), "2032 and thereafter", Option::<f64>::from(self.other_commitment_to_be_paid_after_year_four_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "OtherCommitment", Some("CloudServiceAgreementCommitments"), "Total", Option::<f64>::from(self.other_commitment_cloud_service_agreement_commitments));
        crate::lines::push(&mut v, "OtherCommitmentsFutureMinimumPaymentsRemainderOfFiscalYear", Some("DataCenterLeaseNotYetCommenced"), "Remainder of 2027", Option::<f64>::from(self.other_commitments_future_minimum_payments_remainder_of_fiscal_year_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "OtherCommitmentDueInNextTwelveMonths", Some("DataCenterLeaseNotYetCommenced"), "2028", Option::<f64>::from(self.other_commitment_due_in_next_twelve_months_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "OtherCommitmentDueInSecondYear", Some("DataCenterLeaseNotYetCommenced"), "2029", Option::<f64>::from(self.other_commitment_due_in_second_year_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "OtherCommitmentDueInThirdYear", Some("DataCenterLeaseNotYetCommenced"), "2030", Option::<f64>::from(self.other_commitment_due_in_third_year_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "OtherCommitmentDueInFourthYear", Some("DataCenterLeaseNotYetCommenced"), "2031", Option::<f64>::from(self.other_commitment_due_in_fourth_year_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "nvda:OtherCommitmentToBePaidAfterYearFour", Some("DataCenterLeaseNotYetCommenced"), "2032 and thereafter", Option::<f64>::from(self.other_commitment_to_be_paid_after_year_four_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "OtherCommitment", Some("DataCenterLeaseNotYetCommenced"), "Total", Option::<f64>::from(self.other_commitment_data_center_lease_not_yet_commenced));
        crate::lines::push(&mut v, "OtherCommitmentsFutureMinimumPaymentsRemainderOfFiscalYear", Some("EquityInvestmentCommitments"), "Remainder of 2027", Option::<f64>::from(self.other_commitments_future_minimum_payments_remainder_of_fiscal_year_equity_investment_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInNextTwelveMonths", Some("EquityInvestmentCommitments"), "2028", Option::<f64>::from(self.other_commitment_due_in_next_twelve_months_equity_investment_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInSecondYear", Some("EquityInvestmentCommitments"), "2029", Option::<f64>::from(self.other_commitment_due_in_second_year_equity_investment_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInThirdYear", Some("EquityInvestmentCommitments"), "2030", Option::<f64>::from(self.other_commitment_due_in_third_year_equity_investment_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInFourthYear", Some("EquityInvestmentCommitments"), "2031", Option::<f64>::from(self.other_commitment_due_in_fourth_year_equity_investment_commitments));
        crate::lines::push(&mut v, "nvda:OtherCommitmentToBePaidAfterYearFour", Some("EquityInvestmentCommitments"), "2032 and thereafter", Option::<f64>::from(self.other_commitment_to_be_paid_after_year_four_equity_investment_commitments));
        crate::lines::push(&mut v, "OtherCommitment", Some("EquityInvestmentCommitments"), "Total", Option::<f64>::from(self.other_commitment_equity_investment_commitments));
        crate::lines::push(&mut v, "OtherCommitmentsFutureMinimumPaymentsRemainderOfFiscalYear", Some("CapitalExpenditureObligations"), "Remainder of 2027", Option::<f64>::from(self.other_commitments_future_minimum_payments_remainder_of_fiscal_year_capital_expenditure_obligations));
        crate::lines::push(&mut v, "OtherCommitmentDueInNextTwelveMonths", Some("CapitalExpenditureObligations"), "2028", Option::<f64>::from(self.other_commitment_due_in_next_twelve_months_capital_expenditure_obligations));
        crate::lines::push(&mut v, "OtherCommitmentDueInSecondYear", Some("CapitalExpenditureObligations"), "2029", Option::<f64>::from(self.other_commitment_due_in_second_year_capital_expenditure_obligations));
        crate::lines::push(&mut v, "OtherCommitmentDueInThirdYear", Some("CapitalExpenditureObligations"), "2030", Option::<f64>::from(self.other_commitment_due_in_third_year_capital_expenditure_obligations));
        crate::lines::push(&mut v, "OtherCommitmentDueInFourthYear", Some("CapitalExpenditureObligations"), "2031", Option::<f64>::from(self.other_commitment_due_in_fourth_year_capital_expenditure_obligations));
        crate::lines::push(&mut v, "nvda:OtherCommitmentToBePaidAfterYearFour", Some("CapitalExpenditureObligations"), "2032 and thereafter", Option::<f64>::from(self.other_commitment_to_be_paid_after_year_four_capital_expenditure_obligations));
        crate::lines::push(&mut v, "OtherCommitment", Some("CapitalExpenditureObligations"), "Total", Option::<f64>::from(self.other_commitment_capital_expenditure_obligations));
        crate::lines::push(&mut v, "OtherCommitmentsFutureMinimumPaymentsRemainderOfFiscalYear", Some("FuturePurchaseAndOtherCommitments"), "Remainder of 2027", Option::<f64>::from(self.other_commitments_future_minimum_payments_remainder_of_fiscal_year_future_purchase_and_other_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInNextTwelveMonths", Some("FuturePurchaseAndOtherCommitments"), "2028", Option::<f64>::from(self.other_commitment_due_in_next_twelve_months_future_purchase_and_other_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInSecondYear", Some("FuturePurchaseAndOtherCommitments"), "2029", Option::<f64>::from(self.other_commitment_due_in_second_year_future_purchase_and_other_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInThirdYear", Some("FuturePurchaseAndOtherCommitments"), "2030", Option::<f64>::from(self.other_commitment_due_in_third_year_future_purchase_and_other_commitments));
        crate::lines::push(&mut v, "OtherCommitmentDueInFourthYear", Some("FuturePurchaseAndOtherCommitments"), "2031", Option::<f64>::from(self.other_commitment_due_in_fourth_year_future_purchase_and_other_commitments));
        crate::lines::push(&mut v, "nvda:OtherCommitmentToBePaidAfterYearFour", Some("FuturePurchaseAndOtherCommitments"), "2032 and thereafter", Option::<f64>::from(self.other_commitment_to_be_paid_after_year_four_future_purchase_and_other_commitments));
        crate::lines::push(&mut v, "OtherCommitment", Some("FuturePurchaseAndOtherCommitments"), "Total", Option::<f64>::from(self.other_commitment_future_purchase_and_other_commitments));
        v
    }
}

/// Each filing's FutureCommitments, oldest first, by element (perl/elemental.pl).
pub fn future_commitments() -> &'static [FutureCommitments] {
    static ALL: &[FutureCommitments] = &[
        FutureCommitments {
            date: chrono::NaiveDate::from_ymd_opt(2026, 7, 26).unwrap(),
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_supply_and_capacity_commitments: 92_000_000_000.0,
            other_commitment_due_in_next_twelve_months_supply_and_capacity_commitments: 87_000_000_000.0,
            other_commitment_due_in_second_year_supply_and_capacity_commitments: 88_000_000_000.0,
            other_commitment_due_in_third_year_supply_and_capacity_commitments: 6_000_000_000.0,
            other_commitment_due_in_fourth_year_supply_and_capacity_commitments: 5_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_supply_and_capacity_commitments: 1_000_000_000.0,
            other_commitment_supply_and_capacity_commitments: 279_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_cloud_service_agreement_commitments: 3_000_000_000.0,
            other_commitment_due_in_next_twelve_months_cloud_service_agreement_commitments: 8_000_000_000.0,
            other_commitment_due_in_second_year_cloud_service_agreement_commitments: 7_000_000_000.0,
            other_commitment_due_in_third_year_cloud_service_agreement_commitments: 6_000_000_000.0,
            other_commitment_due_in_fourth_year_cloud_service_agreement_commitments: 4_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_cloud_service_agreement_commitments: 1_000_000_000.0,
            other_commitment_cloud_service_agreement_commitments: 29_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_data_center_lease_not_yet_commenced: 0.0,
            other_commitment_due_in_next_twelve_months_data_center_lease_not_yet_commenced: 1_000_000_000.0,
            other_commitment_due_in_second_year_data_center_lease_not_yet_commenced: 1_000_000_000.0,
            other_commitment_due_in_third_year_data_center_lease_not_yet_commenced: 2_000_000_000.0,
            other_commitment_due_in_fourth_year_data_center_lease_not_yet_commenced: 1_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_data_center_lease_not_yet_commenced: 20_000_000_000.0,
            other_commitment_data_center_lease_not_yet_commenced: 25_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_equity_investment_commitments: 18_000_000_000.0,
            other_commitment_due_in_next_twelve_months_equity_investment_commitments: 3_000_000_000.0,
            other_commitment_due_in_second_year_equity_investment_commitments: 2_000_000_000.0,
            other_commitment_due_in_third_year_equity_investment_commitments: 2_000_000_000.0,
            other_commitment_due_in_fourth_year_equity_investment_commitments: 0.0,
            other_commitment_to_be_paid_after_year_four_equity_investment_commitments: 0.0,
            other_commitment_equity_investment_commitments: 25_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_capital_expenditure_obligations: 7_000_000_000.0,
            other_commitment_due_in_next_twelve_months_capital_expenditure_obligations: 1_000_000_000.0,
            other_commitment_due_in_second_year_capital_expenditure_obligations: 0.0,
            other_commitment_due_in_third_year_capital_expenditure_obligations: 0.0,
            other_commitment_due_in_fourth_year_capital_expenditure_obligations: 0.0,
            other_commitment_to_be_paid_after_year_four_capital_expenditure_obligations: 0.0,
            other_commitment_capital_expenditure_obligations: 8_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_future_purchase_and_other_commitments: 120_000_000_000.0,
            other_commitment_due_in_next_twelve_months_future_purchase_and_other_commitments: 100_000_000_000.0,
            other_commitment_due_in_second_year_future_purchase_and_other_commitments: 98_000_000_000.0,
            other_commitment_due_in_third_year_future_purchase_and_other_commitments: 16_000_000_000.0,
            other_commitment_due_in_fourth_year_future_purchase_and_other_commitments: 10_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_future_purchase_and_other_commitments: 22_000_000_000.0,
            other_commitment_future_purchase_and_other_commitments: 366_000_000_000.0,
        },
        FutureCommitments {
            date: chrono::NaiveDate::from_ymd_opt(2026, 10, 25).unwrap(),
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_supply_and_capacity_commitments: 69_000_000_000.0,
            other_commitment_due_in_next_twelve_months_supply_and_capacity_commitments: 203_000_000_000.0,
            other_commitment_due_in_second_year_supply_and_capacity_commitments: 92_000_000_000.0,
            other_commitment_due_in_third_year_supply_and_capacity_commitments: 10_000_000_000.0,
            other_commitment_due_in_fourth_year_supply_and_capacity_commitments: 8_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_supply_and_capacity_commitments: 8_000_000_000.0,
            other_commitment_supply_and_capacity_commitments: 390_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_cloud_service_agreement_commitments: 2_000_000_000.0,
            other_commitment_due_in_next_twelve_months_cloud_service_agreement_commitments: 7_000_000_000.0,
            other_commitment_due_in_second_year_cloud_service_agreement_commitments: 7_000_000_000.0,
            other_commitment_due_in_third_year_cloud_service_agreement_commitments: 6_000_000_000.0,
            other_commitment_due_in_fourth_year_cloud_service_agreement_commitments: 4_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_cloud_service_agreement_commitments: 2_000_000_000.0,
            other_commitment_cloud_service_agreement_commitments: 28_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_data_center_lease_not_yet_commenced: 0.0,
            other_commitment_due_in_next_twelve_months_data_center_lease_not_yet_commenced: 1_000_000_000.0,
            other_commitment_due_in_second_year_data_center_lease_not_yet_commenced: 2_000_000_000.0,
            other_commitment_due_in_third_year_data_center_lease_not_yet_commenced: 4_000_000_000.0,
            other_commitment_due_in_fourth_year_data_center_lease_not_yet_commenced: 4_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_data_center_lease_not_yet_commenced: 63_000_000_000.0,
            other_commitment_data_center_lease_not_yet_commenced: 74_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_equity_investment_commitments: 5_000_000_000.0,
            other_commitment_due_in_next_twelve_months_equity_investment_commitments: 11_000_000_000.0,
            other_commitment_due_in_second_year_equity_investment_commitments: 2_000_000_000.0,
            other_commitment_due_in_third_year_equity_investment_commitments: 2_000_000_000.0,
            other_commitment_due_in_fourth_year_equity_investment_commitments: 0.0,
            other_commitment_to_be_paid_after_year_four_equity_investment_commitments: 0.0,
            other_commitment_equity_investment_commitments: 20_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_capital_expenditure_obligations: 6_000_000_000.0,
            other_commitment_due_in_next_twelve_months_capital_expenditure_obligations: 0.0,
            other_commitment_due_in_second_year_capital_expenditure_obligations: 0.0,
            other_commitment_due_in_third_year_capital_expenditure_obligations: 0.0,
            other_commitment_due_in_fourth_year_capital_expenditure_obligations: 0.0,
            other_commitment_to_be_paid_after_year_four_capital_expenditure_obligations: 0.0,
            other_commitment_capital_expenditure_obligations: 6_000_000_000.0,
            other_commitments_future_minimum_payments_remainder_of_fiscal_year_future_purchase_and_other_commitments: 82_000_000_000.0,
            other_commitment_due_in_next_twelve_months_future_purchase_and_other_commitments: 222_000_000_000.0,
            other_commitment_due_in_second_year_future_purchase_and_other_commitments: 103_000_000_000.0,
            other_commitment_due_in_third_year_future_purchase_and_other_commitments: 22_000_000_000.0,
            other_commitment_due_in_fourth_year_future_purchase_and_other_commitments: 16_000_000_000.0,
            other_commitment_to_be_paid_after_year_four_future_purchase_and_other_commitments: 73_000_000_000.0,
            other_commitment_future_purchase_and_other_commitments: 518_000_000_000.0,
        },
    ];
    ALL
}

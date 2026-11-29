//! Toyota Motor (TM in New York, 7203.T in Tokyo): what it files that no
//! other company does. Its 20-F (EDGAR) uses its own elements for its leased
//! vehicles and its lending arm (金融事業, kin'yū jigyō, financial services);
//! its yūka shōken hōkokusho (有価証券報告書, EDINET, filer E02144) for its
//! revenue and its parts.

use crate::item::{Item, Reported};

/// Who this company is with each regulator it files with (company.rs
/// dispatches its own elements, names and corrections by these).
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(1094517), crate::Issuer::edinet("E02144")];

/// The item one of Toyota's own elements reports.
pub fn item(tag: &str) -> Option<Item> {
    Some(match tag {
        "tm_VehiclesAndEquipmentOnOperatingLeases" => Item::OperatingLeaseVehiclesNet,
        "tm_CurrentReceivablesRelatedToFinancialServices" => Item::FinanceReceivablesCurrent,
        "tm_NoncurrentReceivablesRelatedToFinancialServices" => Item::FinanceReceivablesNonCurrent,
        // 売上収益 (uriage shūeki), total revenues, and its parts.
        "E02144:TotalNetRevenuesIFRS" => Item::Revenue,
        "E02144:SalesOfProductsIFRS" => Item::AutomotiveRevenue,
        "E02144:FinancingOperationsIFRS" => Item::FinancialServicesRevenue,
        _ => return None,
    })
}

/// The 20-F for fiscal 2019 (0001193125-19-178062) gives 283,243,167 shares
/// outstanding on its cover: a digit short. The years around it have about
/// 2.8 billion (2,909,923,992 in 2018, 2,766,152,532 in 2020), and the issued
/// shares less treasury stock come to about 2.83 billion, so the market cap
/// fell tenfold for the year that count was in effect. Read as ten times
/// it: within a thousand shares, which the filing doesn't say.
pub fn correct(items: &mut [Reported]) {
    for r in items.iter_mut() {
        if r.item == Item::SharesOutstanding && r.val == 283_243_167.0
            && r.filing.as_ref().is_some_and(|f| f.accession == "0001193125-19-178062") {
            r.val *= 10.0;
        }
    }
}

/// What Toyota calls its own sections and rows (its lending arm, its
/// vehicles), which the shared labels don't name: the item each reports.
pub fn label(label: &str) -> Option<Item> {
    match label {
        "Sales of products" => Some(Item::AutomotiveRevenue),
        "Financing operations" => Some(Item::FinancialServicesRevenue),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_2019_cover_count_is_read_with_its_missing_digit() {
        use crate::item::{Filed, Source};
        let filed = |accession: &str| Some(Filed { accession: accession.into(), filed: "2019-06-21".parse().unwrap(),
            source: Source::Edgar, form: "20-F".into(), period_end: Some("2019-03-31".parse().unwrap()) });
        let count = |accession| Reported { ticker: crate::Ticker::new("TM"), date: "2019-03-31".parse().unwrap(),
            p: crate::Period::PointInTime, item: Item::SharesOutstanding, currency: crate::Currency::USD,
            val: 283_243_167.0, filing: filed(accession), derived: false };
        let mut items = vec![count("0001193125-19-178062"), count("another")];
        super::correct(&mut items);
        assert_eq!(items[0].val, 2_832_431_670.0);
        // Only that filing's.
        assert_eq!(items[1].val, 283_243_167.0);
    }
    use super::*;

    #[test]
    fn its_own_elements() {
        assert_eq!(item("tm_VehiclesAndEquipmentOnOperatingLeases"), Some(Item::OperatingLeaseVehiclesNet));
        assert_eq!(item("E02144:TotalNetRevenuesIFRS"), Some(Item::Revenue));
        assert_eq!(item("us-gaap_Revenues"), None);
    }
}

// The statements by business, as Toyota presents them in its 20-F (Item
// 5, "Consolidated Statement of Financial Position on Non-Financial
// Services Businesses and Financial Services Business", and the income
// statement likewise; 0001193125-26-264811, fiscal years to March 31, 2025
// and 2026). Millions of yen. As Berkshire's (brk/mod.rs), each business
// is a struct and the company composes them with the eliminations between
// them, so every total is computed from its parts. The table is in the
// 20-F's text, not its XBRL, so it is transcribed. Equity is given only
// for the whole company; a business's is its net assets (assets less
// liabilities, minority holders' share included).

/// The car business and everything else that isn't lending (Woven by
/// Toyota, housing, unallocated corporate assets).
pub struct NonFinancialServicesBalanceSheet {
    pub cash_and_cash_equivalents: f64,
    pub trade_accounts_and_other_receivable: f64,
    pub other_financial_assets: f64,
    pub inventories: f64,
    pub other_current_assets: f64,
    pub assets_held_for_sale: f64,
    pub property_plant_and_equipment: f64,
    pub other_non_current_assets: f64,

    pub trade_accounts_and_other_payables: f64,
    pub short_term_and_current_portion_of_long_term_debt: f64,
    pub accrued_expenses: f64,
    pub income_taxes_payable: f64,
    pub other_current_liabilities: f64,
    pub liabilities_held_for_sale: f64,
    pub long_term_debt: f64,
    pub retirement_benefit_liabilities: f64,
    pub other_non_current_liabilities: f64,
}

impl NonFinancialServicesBalanceSheet {
    pub fn total_current_assets(&self) -> f64 {
        self.cash_and_cash_equivalents + self.trade_accounts_and_other_receivable + self.other_financial_assets
            + self.inventories + self.other_current_assets + self.assets_held_for_sale
    }
    pub fn total_assets(&self) -> f64 {
        self.total_current_assets() + self.property_plant_and_equipment + self.other_non_current_assets
    }
    pub fn total_current_liabilities(&self) -> f64 {
        self.trade_accounts_and_other_payables + self.short_term_and_current_portion_of_long_term_debt
            + self.accrued_expenses + self.income_taxes_payable + self.other_current_liabilities + self.liabilities_held_for_sale
    }
    pub fn total_liabilities(&self) -> f64 {
        self.total_current_liabilities() + self.long_term_debt + self.retirement_benefit_liabilities + self.other_non_current_liabilities
    }
    pub fn debt(&self) -> f64 {
        self.short_term_and_current_portion_of_long_term_debt + self.long_term_debt
    }
    pub fn net_assets(&self) -> f64 {
        self.total_assets() - self.total_liabilities()
    }
}

/// Toyota Financial Services: retail loans, leases and dealer credit
/// worldwide, funded mostly with debt.
pub struct FinancialServicesBalanceSheet {
    pub cash_and_cash_equivalents: f64,
    pub trade_accounts_and_other_receivable: f64,
    pub receivables_related_to_financial_services_current: f64,
    pub other_financial_assets: f64,
    pub other_current_assets: f64,
    pub receivables_related_to_financial_services_non_current: f64,
    /// Mostly vehicles on operating leases.
    pub property_plant_and_equipment: f64,
    pub other_non_current_assets: f64,

    pub trade_accounts_and_other_payables: f64,
    pub short_term_and_current_portion_of_long_term_debt: f64,
    pub accrued_expenses: f64,
    pub income_taxes_payable: f64,
    pub other_current_liabilities: f64,
    pub long_term_debt: f64,
    pub retirement_benefit_liabilities: f64,
    pub other_non_current_liabilities: f64,
}

impl FinancialServicesBalanceSheet {
    pub fn total_current_assets(&self) -> f64 {
        self.cash_and_cash_equivalents + self.trade_accounts_and_other_receivable
            + self.receivables_related_to_financial_services_current + self.other_financial_assets + self.other_current_assets
    }
    pub fn total_assets(&self) -> f64 {
        self.total_current_assets() + self.receivables_related_to_financial_services_non_current
            + self.property_plant_and_equipment + self.other_non_current_assets
    }
    pub fn total_current_liabilities(&self) -> f64 {
        self.trade_accounts_and_other_payables + self.short_term_and_current_portion_of_long_term_debt
            + self.accrued_expenses + self.income_taxes_payable + self.other_current_liabilities
    }
    pub fn total_liabilities(&self) -> f64 {
        self.total_current_liabilities() + self.long_term_debt + self.retirement_benefit_liabilities + self.other_non_current_liabilities
    }
    pub fn debt(&self) -> f64 {
        self.short_term_and_current_portion_of_long_term_debt + self.long_term_debt
    }
    pub fn net_assets(&self) -> f64 {
        self.total_assets() - self.total_liabilities()
    }
    /// Loans and leases: what it lends.
    pub fn receivables(&self) -> f64 {
        self.receivables_related_to_financial_services_current + self.receivables_related_to_financial_services_non_current
    }
}

pub struct BalanceSheet {
    pub date: chrono::NaiveDate,
    pub non_financial_services: NonFinancialServicesBalanceSheet,
    pub financial_services: FinancialServicesBalanceSheet,
    /// What each business owes the other, taken out of both sides.
    pub elimination_of_assets: f64,
    pub elimination_of_liabilities: f64,
    pub toyota_shareholders_equity: f64,
    pub noncontrolling_interests: f64,
}

impl crate::BalanceSheet for BalanceSheet {
    fn total_assets(&self) -> f64 {
        self.non_financial_services.total_assets() + self.financial_services.total_assets() + self.elimination_of_assets
    }
    fn total_liabilities(&self) -> f64 {
        self.non_financial_services.total_liabilities() + self.financial_services.total_liabilities() + self.elimination_of_liabilities
    }
}

impl BalanceSheet {
    pub fn total_shareholders_equity(&self) -> f64 {
        self.toyota_shareholders_equity + self.noncontrolling_interests
    }
    /// Assets less liabilities less equity: zero, to the rounding of the
    /// table's millions, when every line was read right.
    pub fn imbalance(&self) -> f64 {
        use crate::BalanceSheet as _;
        self.total_assets() - self.total_liabilities() - self.total_shareholders_equity()
    }
}

/// A business's year, down to net income.
pub struct Earnings {
    pub sales_revenues: f64,
    pub cost_of_revenues: f64,
    pub selling_general_and_administrative: f64,
    pub other_income_net: f64,
    pub income_tax_expense: f64,
    pub noncontrolling_interests: f64,
}

impl Earnings {
    pub fn operating_income(&self) -> f64 {
        self.sales_revenues - self.cost_of_revenues - self.selling_general_and_administrative
    }
    pub fn income_before_income_taxes(&self) -> f64 {
        self.operating_income() + self.other_income_net
    }
    pub fn net_income(&self) -> f64 {
        self.income_before_income_taxes() - self.income_tax_expense
    }
    pub fn net_income_attributable_to_toyota(&self) -> f64 {
        self.net_income() - self.noncontrolling_interests
    }
}

/// The year by business. Eliminations are given only for net income, all
/// of it Toyota's.
pub struct IncomeStatement {
    pub year_end: chrono::NaiveDate,
    pub non_financial_services: Earnings,
    pub financial_services: Earnings,
    pub elimination_of_net_income: f64,
}

impl IncomeStatement {
    pub fn net_income(&self) -> f64 {
        self.non_financial_services.net_income() + self.financial_services.net_income() + self.elimination_of_net_income
    }
    pub fn net_income_attributable_to_toyota(&self) -> f64 {
        self.non_financial_services.net_income_attributable_to_toyota()
            + self.financial_services.net_income_attributable_to_toyota() + self.elimination_of_net_income
    }
}

/// Toyota as `captive::Composed`, in yen, beside Ford and GM: the lender
/// as Toyota presents it, the eliminations with the rest. Equity is each
/// business's net assets.
pub fn composed(b: &BalanceSheet, i: &IncomeStatement) -> crate::captive::Composed {
    use crate::captive::{Composed, Totals};
    let (n, f) = (&b.non_financial_services, &b.financial_services);
    let m = 1e6;
    Composed {
        automotive: Totals {
            assets: m * (n.total_assets() + b.elimination_of_assets),
            liabilities: m * (n.total_liabilities() + b.elimination_of_liabilities),
            equity: m * (n.net_assets() + b.elimination_of_assets - b.elimination_of_liabilities),
            debt: Some(m * n.debt()),
            net_income: m * (i.non_financial_services.net_income_attributable_to_toyota() + i.elimination_of_net_income),
        },
        financial: Totals {
            assets: m * f.total_assets(),
            liabilities: m * f.total_liabilities(),
            equity: m * f.net_assets(),
            debt: Some(m * f.debt()),
            net_income: m * i.financial_services.net_income_attributable_to_toyota(),
        },
    }
}

const fn day(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
    match chrono::NaiveDate::from_ymd_opt(y, m, d) { Some(d) => d, None => panic!("no such day") }
}

pub const MARCH_2025: BalanceSheet = BalanceSheet {
    date: day(2025, 3, 31),
    non_financial_services: NonFinancialServicesBalanceSheet {
        cash_and_cash_equivalents: 6_090_957.0,
        trade_accounts_and_other_receivable: 3_689_021.0,
        other_financial_assets: 6_198_376.0,
        inventories: 4_588_755.0,
        other_current_assets: 1_034_507.0,
        assets_held_for_sale: 0.0,
        property_plant_and_equipment: 9_134_857.0,
        other_non_current_assets: 17_556_285.0,
        trade_accounts_and_other_payables: 5_195_204.0,
        short_term_and_current_portion_of_long_term_debt: 1_188_430.0,
        accrued_expenses: 1_729_279.0,
        income_taxes_payable: 454_252.0,
        other_current_liabilities: 3_495_075.0,
        liabilities_held_for_sale: 0.0,
        long_term_debt: 1_547_461.0,
        retirement_benefit_liabilities: 1_001_227.0,
        other_non_current_liabilities: 2_442_382.0,
    },
    financial_services: FinancialServicesBalanceSheet {
        cash_and_cash_equivalents: 2_891_447.0,
        trade_accounts_and_other_receivable: 410_958.0,
        receivables_related_to_financial_services_current: 11_453_249.0,
        other_financial_assets: 1_443_042.0,
        other_current_assets: 414_216.0,
        receivables_related_to_financial_services_non_current: 22_171_786.0,
        property_plant_and_equipment: 6_198_838.0,
        other_non_current_assets: 1_787_250.0,
        trade_accounts_and_other_payables: 674_347.0,
        short_term_and_current_portion_of_long_term_debt: 15_111_977.0,
        accrued_expenses: 137_836.0,
        income_taxes_payable: 51_248.0,
        other_current_liabilities: 2_535_501.0,
        long_term_debt: 21_515_873.0,
        retirement_benefit_liabilities: 18_341.0,
        other_non_current_liabilities: 1_089_654.0,
    },
    elimination_of_assets: -1_462_194.0,
    elimination_of_liabilities: -1_465_650.0,
    toyota_shareholders_equity: 35_924_826.0,
    noncontrolling_interests: 954_088.0,
};

pub const MARCH_2026: BalanceSheet = BalanceSheet {
    date: day(2026, 3, 31),
    non_financial_services: NonFinancialServicesBalanceSheet {
        cash_and_cash_equivalents: 9_885_097.0,
        trade_accounts_and_other_receivable: 3_835_922.0,
        other_financial_assets: 3_211_041.0,
        inventories: 5_120_950.0,
        other_current_assets: 1_288_955.0,
        assets_held_for_sale: 2_016_804.0,
        property_plant_and_equipment: 9_584_748.0,
        other_non_current_assets: 18_451_708.0,
        trade_accounts_and_other_payables: 5_492_355.0,
        short_term_and_current_portion_of_long_term_debt: 976_235.0,
        accrued_expenses: 2_014_207.0,
        income_taxes_payable: 654_751.0,
        other_current_liabilities: 3_844_179.0,
        liabilities_held_for_sale: 694_547.0,
        long_term_debt: 1_823_843.0,
        retirement_benefit_liabilities: 1_002_213.0,
        other_non_current_liabilities: 2_520_522.0,
    },
    financial_services: FinancialServicesBalanceSheet {
        cash_and_cash_equivalents: 2_774_524.0,
        trade_accounts_and_other_receivable: 454_168.0,
        receivables_related_to_financial_services_current: 13_483_501.0,
        other_financial_assets: 1_544_390.0,
        other_current_assets: 489_695.0,
        receivables_related_to_financial_services_non_current: 25_494_405.0,
        property_plant_and_equipment: 7_482_619.0,
        other_non_current_assets: 2_018_407.0,
        trade_accounts_and_other_payables: 777_916.0,
        short_term_and_current_portion_of_long_term_debt: 17_042_885.0,
        accrued_expenses: 142_451.0,
        income_taxes_payable: 56_924.0,
        other_current_liabilities: 3_193_333.0,
        long_term_debt: 23_904_821.0,
        retirement_benefit_liabilities: 20_271.0,
        other_non_current_liabilities: 1_958_944.0,
    },
    elimination_of_assets: -1_614_601.0,
    elimination_of_liabilities: -1_618_136.0,
    toyota_shareholders_equity: 39_918_854.0,
    noncontrolling_interests: 1_101_214.0,
};

pub const FISCAL_2025: IncomeStatement = IncomeStatement {
    year_end: day(2025, 3, 31),
    non_financial_services: Earnings {
        sales_revenues: 43_787_709.0, cost_of_revenues: 35_684_332.0, selling_general_and_administrative: 3_984_469.0,
        other_income_net: 1_622_539.0, income_tax_expense: 1_446_627.0, noncontrolling_interests: 13_589.0,
    },
    financial_services: Earnings {
        sales_revenues: 4_481_180.0, cost_of_revenues: 2_960_227.0, selling_general_and_administrative: 837_435.0,
        other_income_net: -10_309.0, income_tax_expense: 178_000.0, noncontrolling_interests: 11_081.0,
    },
    elimination_of_net_income: -274.0,
};

pub const FISCAL_2026: IncomeStatement = IncomeStatement {
    year_end: day(2026, 3, 31),
    non_financial_services: Earnings {
        sales_revenues: 46_079_610.0, cost_of_revenues: 39_325_176.0, selling_general_and_administrative: 3_830_878.0,
        other_income_net: 1_387_992.0, income_tax_expense: 935_124.0, noncontrolling_interests: 130_786.0,
    },
    financial_services: Earnings {
        sales_revenues: 4_857_115.0, cost_of_revenues: 3_101_062.0, selling_general_and_administrative: 904_331.0,
        other_income_net: 5_672.0, income_tax_expense: 232_086.0, noncontrolling_interests: 6_878.0,
    },
    elimination_of_net_income: -15_970.0,
};

#[cfg(test)]
mod by_business_tests {
    use super::*;
    use crate::BalanceSheet as _;

    /// Within the table's rounding (a million yen or two a total).
    fn near(a: f64, b: f64) { assert!((a - b).abs() <= 2.0, "{} against {}", a, b) }

    #[test]
    fn the_parts_sum_to_the_filing_s_totals() {
        for (b, [nfs_assets, fs_assets, assets, nfs_liab, fs_liab, liab, equity]) in [
            (&MARCH_2025, [48_292_758.0, 46_770_786.0, 93_601_350.0, 17_053_309.0, 41_134_778.0, 56_722_437.0, 36_878_913.0]),
            (&MARCH_2026, [53_395_223.0, 53_741_709.0, 105_522_331.0, 19_022_852.0, 47_097_547.0, 64_502_263.0, 41_020_068.0]),
        ] {
            near(b.non_financial_services.total_assets(), nfs_assets);
            near(b.financial_services.total_assets(), fs_assets);
            near(b.total_assets(), assets);
            near(b.non_financial_services.total_liabilities(), nfs_liab);
            near(b.financial_services.total_liabilities(), fs_liab);
            near(b.total_liabilities(), liab);
            near(b.total_shareholders_equity(), equity);
            // Each line rounded to a million: a few million yen across them.
            assert!(b.imbalance().abs() <= 5.0, "{}", b.imbalance());
        }
    }

    #[test]
    fn the_years_sum_to_the_filing_s_net_income() {
        near(FISCAL_2025.non_financial_services.operating_income(), 4_118_908.0);
        near(FISCAL_2025.financial_services.operating_income(), 683_519.0);
        near(FISCAL_2025.net_income(), 4_789_755.0);
        near(FISCAL_2025.net_income_attributable_to_toyota(), 4_765_086.0);
        near(FISCAL_2026.non_financial_services.operating_income(), 2_923_556.0);
        near(FISCAL_2026.financial_services.operating_income(), 851_722.0);
        near(FISCAL_2026.net_income(), 3_985_761.0);
        near(FISCAL_2026.net_income_attributable_to_toyota(), 3_848_098.0);
    }

    /// The lender is half the assets and carries nearly all the debt.
    #[test]
    fn composed_the_lender_holds_the_debt() {
        let c = composed(&MARCH_2026, &FISCAL_2026);
        assert!((c.financial_share_of_assets() - 0.509).abs() < 0.001);
        assert!((c.financial.debt_to_equity().unwrap() - 6.16).abs() < 0.01);
        assert!(c.automotive.debt_to_equity().unwrap() < 0.1);
        let whole = c.consolidated();
        assert!((whole.assets - MARCH_2026.total_assets() * 1e6).abs() < 1e7);
    }
}

/// One year end by business, totals only (millions of yen): assets,
/// liabilities and debt at the year end, net income to Toyota for the
/// fiscal year ending then. From the split statements in each 20-F (the
/// notes, F-27, in 2021-2024; Item 5 from 2025): March 2020 and 2021 from
/// the 2021 20-F (0001193125-21-197902), 2022 from 2022's
/// (0001193125-22-179197), 2023 and 2024 from 2024's (0001193125-24-167462),
/// 2025 and 2026 from 2026's (`MARCH_2025`, `MARCH_2026`). Net income for
/// fiscal 2020-2024 from the 2022 and 2024 20-Fs' three-year tables. IFRS
/// throughout: Toyota adopted it for fiscal 2021, restating 2020.
pub struct YearByBusiness {
    pub year_end: chrono::NaiveDate,
    /// (assets, liabilities, debt, net income to Toyota)
    pub non_financial_services: (f64, f64, f64, f64),
    pub financial_services: (f64, f64, f64, f64),
    /// (assets, liabilities, net income)
    pub elimination: (f64, f64, f64),
}

const fn year_by_business(y: i32, nfs: (f64, f64, f64, f64), fs: (f64, f64, f64, f64), elimination: (f64, f64, f64)) -> YearByBusiness {
    YearByBusiness { year_end: day(y, 3, 31), non_financial_services: nfs, financial_services: fs, elimination }
}

pub const BY_BUSINESS: [YearByBusiness; 7] = [
    year_by_business(2020, (29_913_101.0, 11_561_815.0, 2_235_107.0, 1_818_022.0), (25_390_541.0, 22_406_131.0, 19_959_141.0, 218_060.0), (-1_331_279.0, -1_334_595.0, 59.0)),
    year_by_business(2021, (35_194_499.0, 14_433_605.0, 3_871_648.0, 1_875_467.0), (28_275_239.0, 24_751_117.0, 22_331_245.0, 369_824.0), (-1_202_599.0, -1_205_911.0, -30.0)),
    year_by_business(2022, (37_151_476.0, 14_334_256.0, 2_580_441.0, 2_369_399.0), (31_681_472.0, 27_347_177.0, 24_459_560.0, 480_716.0), (-1_144_177.0, -1_147_482.0, -4.0)),
    year_by_business(2023, (40_063_653.0, 15_401_019.0, 2_723_736.0, 2_152_509.0), (35_525_441.0, 30_927_158.0, 27_211_545.0, 292_334.0), (-1_285_914.0, -1_289_211.0, 6_475.0)),
    year_by_business(2024, (47_741_447.0, 17_883_171.0, 2_868_197.0, 4_540_311.0), (43_834_183.0, 38_456_401.0, 34_247_564.0, 411_114.0), (-1_461_335.0, -1_464_614.0, -6_492.0)),
    year_by_business(2025, (48_292_758.0, 17_053_309.0, 2_735_891.0, 4_281_231.0), (46_770_786.0, 41_134_778.0, 36_627_850.0, 484_129.0), (-1_462_194.0, -1_465_650.0, -274.0)),
    year_by_business(2026, (53_395_223.0, 19_022_852.0, 2_800_078.0, 3_245_638.0), (53_741_709.0, 47_097_547.0, 40_947_706.0, 618_430.0), (-1_614_601.0, -1_618_136.0, -15_970.0)),
];

impl YearByBusiness {
    /// As `captive::Composed`, in yen: the eliminations with the
    /// automotive part, each business's equity its net assets.
    pub fn composed(&self) -> crate::captive::Composed {
        use crate::captive::{Composed, Totals};
        let ((na, nl, nd, nn), (fa, fl, fd, fn_), (ea, el, en)) = (self.non_financial_services, self.financial_services, self.elimination);
        let m = 1e6;
        Composed {
            automotive: Totals { assets: m * (na + ea), liabilities: m * (nl + el), equity: m * (na + ea - nl - el), debt: Some(m * nd), net_income: m * (nn + en) },
            financial: Totals { assets: m * fa, liabilities: m * fl, equity: m * (fa - fl), debt: Some(m * fd), net_income: m * fn_ },
        }
    }
}

#[cfg(test)]
mod by_year_tests {
    use super::*;

    /// The table's last two years are the full statements' totals.
    #[test]
    fn agrees_with_the_full_statements() {
        for (y, b, i) in [(&BY_BUSINESS[5], &MARCH_2025, &FISCAL_2025), (&BY_BUSINESS[6], &MARCH_2026, &FISCAL_2026)] {
            let (a, c) = (y.composed(), composed(b, i));
            for (x, z) in [(a.automotive.assets, c.automotive.assets), (a.automotive.equity, c.automotive.equity),
                           (a.automotive.debt.unwrap(), c.automotive.debt.unwrap()), (a.automotive.net_income, c.automotive.net_income),
                           (a.financial.assets, c.financial.assets), (a.financial.equity, c.financial.equity),
                           (a.financial.debt.unwrap(), c.financial.debt.unwrap()), (a.financial.net_income, c.financial.net_income)] {
                assert!((x - z).abs() <= 3e6, "{} against {}", x, z);
            }
        }
    }

    /// Each year's parts, with the eliminations, are the consolidated total
    /// assets the 20-Fs give.
    #[test]
    fn sums_to_consolidated_assets() {
        let consolidated = [53_972_363.0, 62_267_140.0, 67_688_771.0, 74_303_180.0, 90_114_296.0, 93_601_350.0, 105_522_331.0];
        for (y, total) in BY_BUSINESS.iter().zip(consolidated) {
            let sum = y.non_financial_services.0 + y.financial_services.0 + y.elimination.0;
            assert!((sum - total).abs() <= 2.0, "{}: {} against {}", y.year_end, sum, total);
        }
    }
}

/// The same totals under US GAAP, fiscal 2003-2019, each year end from
/// its own 20-F's note on the non-financial and financial services
/// businesses (as first reported; the 20-Fs of 2003-2020, fetched from
/// EDGAR and parsed, each year tested to sum to the consolidated total
/// assets). Before 2010 minority interests sat outside liabilities, and in
/// 2016-2019 the Model AA shares as mezzanine equity, so a business's net
/// assets here include them. Toyota restated fiscal 2020 under IFRS, so
/// the series joins `BY_BUSINESS` there.
pub const BY_BUSINESS_US_GAAP: [YearByBusiness; 17] = [
    year_by_business(2003, (13_527_624.0, 6_709_431.0, 1_708_646.0, 729_170.0), (7_392_486.0, 6_774_722.0, 6_276_225.0, 22_377.0), (-767_136.0, -767_645.0, -605.0)),
    year_by_business(2004, (14_778_027.0, 6_870_447.0, 1_552_821.0, 1_074_758.0), (8_138_297.0, 7_428_969.0, 6_844_375.0, 87_539.0), (-876_096.0, -884_048.0, -199.0)),
    year_by_business(2005, (15_785_047.0, 7_096_755.0, 1_521_477.0, 1_047_741.0), (9_487_248.0, 8_626_258.0, 7_864_772.0, 123_975.0), (-937_284.0, -937_881.0, -456.0)),
    year_by_business(2006, (18_064_789.0, 8_005_502.0, 1_596_340.0, 1_264_223.0), (11_613_508.0, 10_523_342.0, 9_666_870.0, 107_952.0), (-946_702.0, -947_278.0, 5.0)),
    year_by_business(2007, (19_767_982.0, 8_540_977.0, 1_514_459.0, 1_531_093.0), (13_735_434.0, 12_498_598.0, 11_445_962.0, 112_987.0), (-928_637.0, -929_132.0, -48.0)),
    year_by_business(2008, (19_417_028.0, 7_992_216.0, 1_300_745.0, 1_671_859.0), (13_942_372.0, 12_841_440.0, 11_677_611.0, 45_995.0), (-901_080.0, -901_530.0, 25.0)),
    year_by_business(2009, (16_299_109.0, 6_590_065.0, 1_791_204.0, -368_569.0), (13_631_662.0, 12_740_448.0, 11_603_726.0, -68_388.0), (-868_734.0, -869_213.0, 20.0)),
    year_by_business(2010, (17_793_308.0, 7_891_727.0, 1_960_607.0, 84_115.0), (13_274_953.0, 12_246_418.0, 11_148_195.0, 125_453.0), (-718_974.0, -719_301.0, -112.0)),
    year_by_business(2011, (16_942_678.0, 7_070_449.0, 1_562_074.0, 187_393.0), (13_365_394.0, 12_317_648.0, 11_197_635.0, 223_071.0), (-489_906.0, -489_955.0, -2_281.0)),
    year_by_business(2012, (17_967_105.0, 8_060_674.0, 1_557_530.0, 103_978.0), (13_172_548.0, 12_012_521.0, 10_814_011.0, 179_625.0), (-488_688.0, -488_708.0, -44.0)),
    year_by_business(2013, (19_862_959.0, 8_520_352.0, 1_283_695.0, 763_714.0), (16_231_473.0, 14_803_798.0, 13_276_797.0, 198_297.0), (-611_115.0, -613_689.0, 152.0)),
    year_by_business(2014, (23_279_073.0, 9_774_087.0, 1_245_522.0, 1_627_453.0), (18_943_587.0, 17_232_698.0, 15_529_459.0, 195_698.0), (-785_187.0, -788_299.0, -32.0)),
    year_by_business(2015, (26_259_438.0, 10_704_765.0, 1_248_808.0, 1_941_007.0), (22_378_941.0, 20_287_044.0, 18_207_230.0, 232_353.0), (-908_549.0, -909_308.0, -22.0)),
    year_by_business(2016, (26_651_065.0, 10_728_824.0, 1_288_962.0, 2_092_939.0), (21_709_010.0, 19_545_078.0, 17_477_310.0, 219_455.0), (-932_478.0, -934_491.0, 300.0)),
    year_by_business(2017, (27_241_958.0, 10_847_710.0, 1_456_540.0, 1_685_323.0), (22_507_613.0, 20_232_915.0, 18_225_898.0, 145_639.0), (-999_385.0, -999_392.0, 147.0)),
    year_by_business(2018, (28_363_195.0, 11_158_343.0, 1_364_653.0, 1_975_101.0), (23_055_981.0, 20_338_764.0, 18_557_134.0, 518_884.0), (-1_110_927.0, -1_110_934.0, -2.0)),
    year_by_business(2019, (28_984_887.0, 11_293_144.0, 1_537_536.0, 1_660_265.0), (24_044_700.0, 21_171_274.0, 19_215_537.0, 222_585.0), (-1_092_638.0, -1_092_679.0, 23.0)),
];

#[cfg(test)]
mod us_gaap_tests {
    use super::*;

    /// Each year's parts, with the eliminations, are the consolidated total
    /// assets of its 20-F.
    #[test]
    fn sums_to_consolidated_assets() {
        let consolidated = [20_152_974.0, 22_040_228.0, 24_335_011.0, 28_731_595.0, 32_574_779.0, 32_458_320.0,
            29_062_037.0, 30_349_287.0, 29_818_166.0, 30_650_965.0, 35_483_317.0, 41_437_473.0, 47_729_830.0,
            47_427_597.0, 48_750_186.0, 50_308_249.0, 51_936_949.0];
        for (y, total) in BY_BUSINESS_US_GAAP.iter().zip(consolidated) {
            let sum = y.non_financial_services.0 + y.financial_services.0 + y.elimination.0;
            assert_eq!(sum, total, "{}", y.year_end);
        }
    }

    /// And the liabilities, where the 20-F gives the consolidated total
    /// (2018 and 2019, whose lines wrap).
    #[test]
    fn liabilities_sum() {
        for (y, total) in [(&BY_BUSINESS_US_GAAP[15], 30_386_173.0), (&BY_BUSINESS_US_GAAP[16], 31_371_739.0)] {
            assert_eq!(y.non_financial_services.1 + y.financial_services.1 + y.elimination.1, total);
        }
    }
}

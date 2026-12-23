use std::fmt::Display;
use std::str::FromStr;

// The items, each by its canonical name (us-gaap's element, from December
// 2026), as
//
//     Name => [label regexes] @ [XBRL elements]
//
// its labels: the regexes a filing's tables print it by match, its
// wordings over the years and across companies, the canon the specs name
// it by (perl/Items.pm, generated from here); its elements: the XBRL tags
// that report it in any taxonomy (us-gaap's without their prefix,
// "ifrs-full_", EDINET's "jppfs_cor:" and "jpigp_cor:"), most inclusive
// first, so a filing reporting it twice is read for the total (a tag's
// rank, its place). The sources' literal labels (sources::edgar::labels...)
// match these; a company's own labels and elements are its module's.
macro_rules! items {
    (
        pub enum $item:ident {
            $($variant:ident $(=> [$($label:literal),* $(,)?])? $(@ [$($tag:literal),* $(,)?])?),* $(,)?
        }
    ) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, serde::Serialize, uniffi::Enum)]
        pub enum $item {
            $($variant),*
        }

        impl $item {
            /// Every item.
            pub const ALL: [$item; 109] = [
                $($item::$variant,)*
            ];

            /// The regexes (Perl's and Rust's alike) a filing's printed
            /// label for the item matches: every wording of it seen, across
            /// companies and years.
            pub fn labels(&self) -> &'static [&'static str] {
                match self {
                    $($item::$variant => &[$($($label),*)?],)*
                }
            }

            /// The XBRL elements that report the item, most inclusive
            /// first.
            pub fn tags(&self) -> &'static [&'static str] {
                match self {
                    $($item::$variant => &[$($($tag),*)?],)*
                }
            }
        }

        /// An item by its canonical name ("Revenue", ignoring ASCII case),
        /// as the stores keep it.
        impl FromStr for $item {
            type Err = ItemError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let trimmed = s.trim();
                $(
                    if trimmed.eq_ignore_ascii_case(stringify!($variant)) {
                        return Ok($item::$variant);
                    }
                )*
                Err(ItemError::ItemNotFound)
            }
        }
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unit {
    Money,
    Shares,
    PerShare,
}

impl Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

items! {
    pub enum Item {
        // 現金及び現金同等物 (genkin oyobi genkin dōtōbutsu): cash and cash equivalents
        CashAndCashEquivalents => [r"^Cash and cash equivalents$", r"^現金及び現金同等物$" /* genkin oyobi genkin dōtōbutsu */, r"^現金及約當現金(總額)?$" /* xiànjīn jí yuēdāng xiànjīn (zǒng'é) */] @ ["CashAndCashEquivalentsAtCarryingValue", "ifrs-full_CashAndCashEquivalents", "jpigp_cor:CashAndCashEquivalentsIFRS", "jppfs_cor:CashAndCashEquivalents"],
        // TODO(atec): Short-term investments
        MarketableSecurities => [r"^(Marketable (debt )?securities|Short-term (investments|marketable securities))$"] @ ["MarketableSecuritiesCurrent", "AvailableForSaleSecuritiesCurrent", "DebtSecuritiesCurrent", "ShortTermInvestments", "AvailableForSaleSecuritiesDebtSecuritiesCurrent", "DebtSecuritiesAvailableForSaleExcludingAccruedInterestCurrent", "MarketableSecurities"],
        // 営業債権及びその他の債権 (eigyō saiken oyobi sonota no saiken): trade and other receivables
        // 受取手形及び売掛金 (uketori tegata oyobi urikakekin): notes and accounts receivable
        AccountsReceivableNet => [r"^Accounts receivable(, net|, less allowances.*)?$", r"^(営業債権及びその他の債権|受取手形及び売掛金)$" /* eigyō saiken oyobi sono ta no saiken, uketori tegata oyobi urikakekin */, r"^應收帳款淨額$" /* yìngshōu zhàngkuǎn jìng'é */] @ ["AccountsReceivableNetCurrent", "jpigp_cor:TradeAndOtherReceivablesCAIFRS", "jppfs_cor:NotesAndAccountsReceivableTrade"],
        VendorNonTradeReceivables => [r"^Vendor non-trade receivables$"] @ ["NontradeReceivablesCurrent"],
        // 棚卸資産 (tanaoroshi shisan): inventories
        Inventories => [r"^Inventor(y|ies)(, net)?$", r"^棚卸資産$" /* tanaoroshi shisan */, r"^存貨(合計)?$" /* cúnhuò (héjì) */] @ ["InventoryNet", "ifrs-full_Inventories", "jpigp_cor:InventoriesCAIFRS"],
        PrepaidExpensesAndOtherCurrentAssets => [r"^Prepaid expenses and other( current assets)?$"] @ ["PrepaidExpenseAndOtherAssetsCurrent"],
        OtherCurrentAssets => [r"^Other current assets$"] @ ["OtherAssetsCurrent", "ifrs-full_OtherCurrentAssets"],
        // 流動資産 (ryūdō shisan): current assets
        // 流動資産合計 (ryūdō shisan gōkei): total current assets
        TotalCurrentAssets => [r"^Total current assets$", r"^流動資産(合計)?$" /* ryūdō shisan (gōkei) */, r"^流動資產合計$" /* liúdòng zīchǎn héjì */] @ ["AssetsCurrent", "ifrs-full_CurrentAssets", "jpigp_cor:CurrentAssetsIFRS", "jppfs_cor:CurrentAssets"],

        OperatingLeaseVehiclesNet => [r"^(Operating lease vehicles, net|Equipment on operating leases)$", r"^Operating Lease Vehicles$"] @ ["PropertySubjectToOrAvailableForOperatingLeaseNet", "DeferredCostsLeasingNetNoncurrent"],
        // A car maker's lending arm: loans and leases to buyers and dealers
        // (金融事業, kin'yū jigyō, financial services, in Japanese filings).
        FinanceReceivablesCurrent @ ["NotesAndLoansReceivableNetCurrent"],
        FinanceReceivablesNonCurrent @ ["NotesAndLoansReceivableNetNoncurrent"],
        SolarEnergySystemsNet => [r"^(Solar energy systems,( leased and to be leased,)?|Energy generation and storage systems,) net$", r"^Solar Energy Systems$"],

        // 有形固定資産 (yūkei kotei shisan): property, plant and equipment
        PropertyAndEquipmentNet => [r"^Property(, plant)? and equipment, net$", r"^有形固定資産$" /* yūkei kotei shisan */, r"^不動產、廠房及設備(合計)?$" /* bùdòngchǎn, chǎngfáng jí shèbèi (héjì) */] @ ["PropertyPlantAndEquipmentNet", "PropertyPlantAndEquipmentAndFinanceLeaseRightOfUseAssetAfterAccumulatedDepreciationAndAmortization", "ifrs-full_PropertyPlantAndEquipment", "jpigp_cor:PropertyPlantAndEquipmentIFRS", "jppfs_cor:PropertyPlantAndEquipment"],
        OperatingLeaseAssets => [r"^Operating lease (right-of-use )?assets$"] @ ["OperatingLeaseRightOfUseAsset", "ifrs-full_RightofuseAssets"],
        // のれん (noren): goodwill (literally the shop curtain)
        Goodwill => [r"^Goodwill$", r"^のれん$" /* noren */] @ ["Goodwill", "jpigp_cor:GoodwillIFRS", "jppfs_cor:Goodwill"],
        DigitalAssets => [r"^Digital assets(, net)?$"] @ ["CryptoAssetFairValueNoncurrent"],
        // 無形資産 (mukei shisan): intangible assets
        IntangibleAssetsNet => [r"^Intangible assets, net$", r"^無形資産$" /* mukei shisan */, r"^無形資產(合計)?$" /* wúxíng zīchǎn (héjì) */] @ ["IntangibleAssetsNetExcludingGoodwill", "jpigp_cor:IntangibleAssetsIFRS"],
        // 繰延税金資産 (kurinobe zeikin shisan): deferred tax assets
        DeferredIncomeTaxAssets => [r"^Deferred (tax assets|[Ii]ncome [Tt]ax assets(, non-current)?)$", r"^繰延税金資産$" /* kurinobe zeikin shisan */] @ ["DeferredIncomeTaxAssetsNet", "DeferredTaxAssetsNetCurrent", "DeferredTaxAssetsLiabilitiesNetCurrent", "DeferredTaxAssetsLiabilitiesNetNoncurrent", "ifrs-full_DeferredTaxAssets", "jpigp_cor:DeferredTaxAssetsIFRS", "jppfs_cor:DeferredTaxAssets"],
        // TODO(atec): Digital assets, net
        NonMarketableEquitySecurities => [r"^Non-marketable equity securities$"],
        OtherAssets => [r"^(Other (non-current )?assets|Deposits and other assets)$"] @ ["OtherAssetsNoncurrent", "OtherAssets", "ifrs-full_OtherNoncurrentAssets"],
        // 非流動資産 (hi-ryūdō shisan): non-current assets
        // 固定資産 (kotei shisan): fixed assets
        TotalNonCurrentAssets => [r"^Total non-current assets$", r"^(非流動資産|固定資産)$" /* hiryūdō shisan, kotei shisan */] @ ["AssetsNoncurrent", "ifrs-full_NoncurrentAssets", "jpigp_cor:NonCurrentAssetsIFRS", "jppfs_cor:NoncurrentAssets"],

        // 資産合計 (shisan gōkei): total assets
        // 総資産 (sō shisan): total assets
        TotalAssets => [r"^Total assets$", r"^(資産合計|総資産)$" /* shisan gōkei, sōshisan */, r"^資產總(計|額)$" /* zīchǎn zǒngjì, zīchǎn zǒng'é */] @ ["Assets", "ifrs-full_Assets", "jpigp_cor:AssetsIFRS", "jppfs_cor:Assets"],

        // 営業債務及びその他の債務 (eigyō saimu oyobi sonota no saimu): trade and other payables
        // 支払手形及び買掛金 (shiharai tegata oyobi kaikakekin): notes and accounts payable
        AccountsPayable => [r"^Accounts payable$", r"^(営業債務及びその他の債務|支払手形及び買掛金)$" /* eigyō saimu oyobi sono ta no saimu, shiharai tegata oyobi kaikakekin */] @ ["AccountsPayableCurrent", "ifrs-full_TradeAndOtherCurrentPayablesToTradeSuppliers", "jpigp_cor:TradeAndOtherPayablesCLIFRS", "jppfs_cor:NotesAndAccountsPayableTrade"],
        AccruedAndOtherCurrentLiabilities => [r"^Accrued (and other current liabilities|liabilities( and other( current liabilities)?)?)$"] @ ["AccruedLiabilitiesCurrent"],
        DeferredRevenue => [r"^Deferred revenue$"] @ ["ContractWithCustomerLiabilityCurrent", "DeferredRevenueCurrent"],
        // TODO(atec): Current portion of debt and finance leases
        // Its elements as filers use them: Oracle's notes payable, Broadcom's
        // debt with its leases, Cloudflare's convertible notes.
        ShortTermDebt => [r"^((Convertible )?[Ss]hort-term debt|Convertible debt, short-term|Current portion of (long-term )?debt and (finance|capital) leases)$"] @ ["DebtCurrent", "LongTermDebtCurrent", "LongTermDebtAndCapitalLeaseObligationsCurrent", "NotesPayableCurrent", "NotesAndLoansPayableCurrent", "ConvertibleDebtCurrent"],
        CommercialPaper => [r"^Commercial paper( and repurchase agreements?)?$"] @ ["CommercialPaper"],
        TermDebt => [r"^Term debt$"],
        OtherCurrentLiabilities => [r"^Other current liabilities$"] @ ["OtherLiabilitiesCurrent"],
        // 流動負債 (ryūdō fusai): current liabilities
        // 流動負債合計 (ryūdō fusai gōkei): total current liabilities
        TotalCurrentLiabilities => [r"^Total current liabilities$", r"^流動負債(合計)?$" /* ryūdō fusai (gōkei) */, r"^流動負債合計$" /* liúdòng fùzhài héjì */] @ ["LiabilitiesCurrent", "ifrs-full_CurrentLiabilities", "jpigp_cor:TotalCurrentLiabilitiesIFRS", "jppfs_cor:CurrentLiabilities"],
        // Likewise: Broadcom's and Micron's with their leases, Oracle's
        // notes and loans, Cloudflare's convertible notes.
        LongTermDebt => [r"^Long-term debt$"] @ ["LongTermDebtNoncurrent", "LongTermDebt", "LongTermDebtAndCapitalLeaseObligations", "LongTermNotesAndLoans", "LongTermNotesPayable", "ConvertibleDebtNoncurrent"],
        DebtAndFinanceLeasesNetOfCurrentPortion => [r"^(Long-term )?[Dd]ebt and (finance|capital) leases, net of current portion$"],
        DeferredRevenueNetOfCurrentPortion => [r"^Deferred revenue, (net of|less) current portion$"] @ ["ContractWithCustomerLiabilityNoncurrent", "DeferredRevenueNoncurrent"],
        LongTermOperatingLeaseLiabilities => [r"^Long-term operating lease liabilities$"] @ ["OperatingLeaseLiabilityNoncurrent"],
        OtherLongTermLiabilities => [r"^(Other (long-term|non-current) liabilities|Long-term liabilities|Deferred tax and other long-term liabilities)$"] @ ["OtherLiabilitiesNoncurrent"],
        // OtherLongTermLiabilities by another name: no label or element of
        // its own, kept so that rows stored under it still parse.
        OtherNonCurrentLiabilities,
        // 非流動負債 (hi-ryūdō fusai): non-current liabilities
        // 固定負債 (kotei fusai): fixed liabilities
        TotalNonCurrentLiabilities => [r"^Total non-current liabilities$", r"^(非流動負債|固定負債)$" /* hiryūdō fusai, kotei fusai */] @ ["LiabilitiesNoncurrent", "ifrs-full_NoncurrentLiabilities", "jpigp_cor:NonCurrentLabilitiesIFRS", "jpigp_cor:NonCurrentLiabilitiesIFRS", "jppfs_cor:NoncurrentLiabilities"],

        // 負債合計 (fusai gōkei): total liabilities
        TotalLiabilities => [r"^Total liabilities$", r"^負債合計$" /* fusai gōkei */, r"^負債總(計|額)$" /* fùzhài zǒngjì, fùzhài zǒng'é */] @ ["Liabilities", "ifrs-full_Liabilities", "jpigp_cor:LiabilitiesIFRS", "jppfs_cor:Liabilities"],
        // Book value: the parent's equity first, total equity where that is all
        // a company reports.
        // 親会社の所有者に帰属する持分 (oyagaisha no shoyūsha ni kizoku suru mochibun): equity attributable to owners of the parent
        // 純資産合計 (jun shisan gōkei): total net assets
        // Borrowings on the face of the balance sheet, current and
        // non-current, summed (see `filing::total_debt`).
        TotalDebt,
        // A car maker's debt by business, where its balance sheet splits it
        // into its vehicles and its lending arm (sections named as for revenue).
        AutomotiveDebt,
        FinancialServicesDebt,
        StockholdersEquity => [r"^Total (stock|share)holders' (equity|deficit)( \(deficit\))?$", r"^(親会社の所有者に帰属する持分|純資産合計)$" /* oyagaisha no shoyūsha ni kizoku suru mochibun, junshisan gōkei */, r"^歸屬於母公司業主之權益合計$" /* guīshǔ yú mǔgōngsī yèzhǔ zhī quányì héjì */] @ ["StockholdersEquity", "StockholdersEquityIncludingPortionAttributableToNoncontrollingInterest", "ifrs-full_EquityAttributableToOwnersOfParent", "ifrs-full_Equity", "jpigp_cor:EquityAttributableToOwnersOfParentIFRS", "jpigp_cor:EquityIFRS", "jppfs_cor:NetAssets"],

        // 売上高 (uriagedaka): net sales
        // 売上収益 (uriage shūeki): revenue
        // 営業収益 (eigyō shūeki): operating revenue: banks, brokers, utilities
        // Parts of revenue, from a statement's segment sections (see
        // `Item::part_of`): a car maker's vehicles against its lending arm.
        // Sections are named by member ("Automotive Revenues", "Automotive");
        // a name that is one company's own (its lending arm's) is its
        // module's `label` (sources::edgar::labels::label_item, sources::edinet::labels::label_item).
        AutomotiveRevenue => [r"^(Total )?[Aa]utomotive( [Rr]evenues)?$"],
        // 金融事業 (kin'yū jigyō): financial services.
        FinancialServicesRevenue => [r"^Financial services$", r"^金融事業$" /* kin'yū jigyō */],
        // Emission credits sold to other car makers.
        RegulatoryCreditsRevenue => [r"^Automotive regulatory credits$"],
        // The last four elements are other kinds of total: a bank's "total net
        // revenues", contract revenue including taxes collected (only on a row
        // that says revenue: see filing::row_item), a utility's regulated and
        // unregulated operating revenue, and an older services total. Last, so
        // a statement's usual total still outranks them. Which companies use
        // them is said in their own modules (gs). Banks that show no total
        // (net interest income and non-interest income apart) have none.
        Revenue => [r"^Total net sales$", r"^Net sales$", r"^Revenue$", r"^(Total )?[Rr]evenues$", r"^(売上高|売上収益|営業収益)$" /* uriagedaka, uriage shūeki, eigyō shūeki */, r"^營業收入合計$" /* yíngyè shōurù héjì */, r"^淨收益$" /* jìng shōuyì: a financial holding company's net revenue */] @ ["Revenues", "RevenueFromContractWithCustomerExcludingAssessedTax", "SalesRevenueNet", "SalesRevenueGoodsNet", "ifrs-full_Revenue", "ifrs-full_RevenueFromContractsWithCustomers", "RevenueNotFromContractWithCustomer", "RevenuesNetOfInterestExpense", "RevenueFromContractWithCustomerIncludingAssessedTax", "RegulatedAndUnregulatedOperatingRevenue", "SalesRevenueServicesNet", "jpigp_cor:RevenueIFRS", "jpigp_cor:NetSalesIFRS", "jppfs_cor:NetSales", "jppfs_cor:OperatingRevenue1", "jppfs_cor:OperatingRevenue2", "jpcrp_cor:RevenueIFRSSummaryOfBusinessResults", "jpcrp_cor:NetSalesSummaryOfBusinessResults"],
        // 売上原価 (uriage genka): cost of sales
        // A bank's two kinds of income; their sum is its revenue where it
        // prints no total (derive_bank_revenue).
        NetInterestIncome => [r"^Net interest income$", r"^利息淨收益$" /* lìxī jìng shōuyì */] @ ["InterestIncomeExpenseNet", "ifrs-full_InterestRevenueExpense"],
        NoninterestIncome => [r"^(Total )?[Nn]on-?interest (income|revenue)$", r"^利息以外淨收益$" /* lìxī yǐwài jìng shōuyì */] @ ["NoninterestIncome"],
        CostOfRevenue => [r"^Total cost of sales$", r"^Cost of sales:?( ?\(\d\))?$", r"^(Total )?[Cc]ost of revenues?$", r"^売上原価$" /* uriage genka */, r"^營業成本合計$" /* yíngyè chéngběn héjì */] @ ["CostOfRevenue", "CostOfGoodsAndServicesSold", "CostOfGoodsSold", "ifrs-full_CostOfSales", "jpigp_cor:CostOfSalesIFRS", "jppfs_cor:CostOfSales"],

//        AutomotiveSalesRevenue => ["Automotive sales"],
//        AutomotiveRegulatoryCredits => ["Automotive regulatory credits"],
//        AutomotiveLeasingRevenue => ["Automotive leasing"],
//        EnergyGenerationAndStorageRevenue => ["Energy generation and storage"],
//        ServicesAndOtherRevenue => ["Services and other"],
//
//        AutomotiveSalesCost => ["Automotive sales"],
//        AutomotiveLeasingCost => ["Automotive leasing"],
//        EnergyGenerationAndStorageCost => ["Energy generation and storage"],
//        ServicesAndOtherCost => ["Services and other"],

        // 売上総利益 (uriage sōrieki): gross profit
        GrossProfit => [r"^(Total )?[Gg]ross profit$", r"^売上総利益$" /* uriage sōrieki */, r"^營業毛利（毛損）淨額$" /* yíngyè máolì (máosǔn) jìng'é */, r"^營業毛利（毛損）$" /* yíngyè máolì (máosǔn) */] @ ["GrossProfit", "ifrs-full_GrossProfit", "jpigp_cor:GrossProfitIFRS", "jppfs_cor:GrossProfit"],

        ResearchAndDevelopment => [r"^Research and development.*$", r"^Research and development$", r"^Research and development\b.*$", r"^研究發展費用(合計)?$" /* yánjiū fāzhǎn fèiyòng (héjì) */] @ ["ResearchAndDevelopmentExpense", "ResearchAndDevelopmentExpenseExcludingAcquiredInProcessCost", "ResearchAndDevelopmentExpenseSoftwareExcludingAcquiredInProcessCost", "ifrs-full_ResearchAndDevelopmentExpense"],
        // 販売費及び一般管理費 (hanbaihi oyobi ippan kanrihi): selling, general and administrative expenses
        SalesGeneralAndAdministrative => [r"^Selling, general,? and administrative.*$", r"^Sales, general and administrative$", r"^Selling, general and administrative$", r"^販売費及び一般管理費$" /* hanbaihi oyobi ippan kanrihi */] @ ["SellingGeneralAndAdministrativeExpense", "jpigp_cor:SellingGeneralAndAdministrativeExpensesIFRS", "jppfs_cor:SellingGeneralAndAdministrativeExpenses"],
        RestructuringAndOther => [r"^Restructuring and other( charges)?$"] @ ["RestructuringCharges", "RestructuringSettlementAndImpairmentProvisions"],
        TotalOperatingExpenses => [r"^Total operating expenses$"] @ ["OperatingExpenses", "ifrs-full_OperatingExpenseExcludingCostOfSales"],
        // 営業利益 (eigyō rieki): operating income
        OperatingIncome => [r"^(Operating income|Income( \(loss\))? from operations)$", r"^営業利益$" /* eigyō rieki */, r"^營業利益（損失）$" /* yíngyè lìyì (sǔnshī) */] @ ["OperatingIncomeLoss", "ifrs-full_ProfitLossFromOperatingActivities", "jpigp_cor:OperatingProfitLossIFRS", "jppfs_cor:OperatingIncome"],
        // 経常利益 (keijō rieki): ordinary income, operating income plus
        // non-operating gains and losses, before extraordinary items. Japan's
        // headline profit; US GAAP and IFRS have no such line.
        OrdinaryIncome => [r"^Ordinary income$", r"^経常利益$" /* keijō rieki */] @ ["jppfs_cor:OrdinaryIncome"],

        InterestIncome => [r"^Interest income$"] @ ["InvestmentIncomeInterest", "ifrs-full_RevenueFromInterest"],
        InterestExpense => [r"^Interest expense$"] @ ["InterestExpense", "InterestExpenseNonoperating"],
        OtherIncomeNet => [r"^Other (\(expense\) income|income \(expense\)|income|expense), net$"] @ ["OtherNonoperatingIncomeExpense", "OtherNonoperatingIncome"],
        TotalOtherIncomeNet => [r"^Other income/\(expense\), net$", r"^Other income and expense$", r"^Interest and other income, net$", r"^Total other income, net$"] @ ["NonoperatingIncomeExpense"],
        // 税引前利益 (zeibikimae rieki): profit before tax
        // 税金等調整前当期純利益 (zeikin-tō chōsei-mae tōki jun rieki): income before income taxes
        IncomeBeforeIncomeTax => [r"^Income( \(loss\))? before income tax(es)?$", r"^(税引前利益|税金等調整前当期純利益)$" /* zeibikimae rieki, zeikintō chōseimae tōki junrieki */, r"^繼續營業單位稅前淨利（淨損）$" /* jìxù yíngyè dānwèi shuìqián jìnglì (jìngsǔn) */, r"^稅前淨利（淨損）$" /* shuìqián jìnglì (jìngsǔn) */] @ ["IncomeLossFromContinuingOperationsBeforeIncomeTaxesExtraordinaryItemsNoncontrollingInterest", "IncomeLossFromContinuingOperationsBeforeIncomeTaxesMinorityInterestAndIncomeLossFromEquityMethodInvestments", "ifrs-full_ProfitLossBeforeTax", "jpigp_cor:ProfitLossBeforeTaxIFRS", "jppfs_cor:IncomeBeforeIncomeTaxes"],

        // 法人所得税費用 (hōjin shotokuzei hiyō): income tax expense
        // 法人税等合計 (hōjinzei-tō gōkei): total income taxes
        IncomeTaxExpense => [r"^Provision for income taxes$", r"^Provision for taxes$", r"^Income tax expense( \(benefit\))?$", r"^(\(Benefit from\) )?[Pp]rovision for( \(benefit from\))? income taxes$", r"^(法人所得税費用|法人税等合計)$" /* hōjin shotokuzei hiyō, hōjinzeitō gōkei */, r"^所得稅費用（利益）合計$" /* suǒdéshuì fèiyòng (lìyì) héjì */] @ ["IncomeTaxExpenseBenefit", "ifrs-full_IncomeTaxExpenseContinuingOperations", "jpigp_cor:IncomeTaxExpenseIFRS", "jppfs_cor:IncomeTaxes"],
        // 当期利益 (tōki rieki): profit for the period
        // 当期純利益 (tōki jun rieki): net income for the period
        // 親会社株主に帰属する当期純利益 (oyagaisha kabunushi ni kizoku suru tōki jun rieki): net income attributable to owners of the parent
        // Net income as the standards define it: the parent's (us-gaap
        // NetIncomeLoss, IFRS's attributable to owners of the parent), what
        // EPS and return on equity are about. Available to common
        // stockholders (after preferred dividends) only where that isn't
        // tagged; the consolidated figure (ProfitLoss, below) where neither
        // is (derive_net_income).
        NetIncome => [r"^Net ([Ii]ncome|[Ll]oss|income \(loss\)|\(loss\) income)$", r"^親会社株主に帰属する当期純利益$" /* oyagaisha kabunushi ni kizoku suru tōki junrieki */, r"^母公司業主（淨利／損）$" /* mǔgōngsī yèzhǔ (jìnglì/sǔn): the parent's owners' */, r"^本期淨利（淨損）$" /* běnqī jìnglì (jìngsǔn): including minorities */] @ ["NetIncomeLoss", "ifrs-full_ProfitLossAttributableToOwnersOfParent", "NetIncomeLossAvailableToCommonStockholdersBasic", "jpigp_cor:ProfitLossAttributableToOwnersOfParentIFRS", "jppfs_cor:ProfitLossAttributableToOwnersOfParent"],
        // 当期利益 (tōki rieki), 当期純利益: profit for the period, all owners.
        // The consolidated figure, minority interests included.
        ProfitLoss => [r"^当期(純)?利益$" /* tōki (jun)rieki */] @ ["ProfitLoss", "ifrs-full_ProfitLoss", "jpigp_cor:ProfitLossIFRS", "jppfs_cor:ProfitLoss"],

        // Per share and share counts, for valuation (market cap, P/E). Read
        // by tag only: their labels ("Basic", "Diluted") say nothing alone.
        // 基本的１株当たり当期利益 (kihonteki hitokabu atari tōki rieki): basic earnings per share
        // １株当たり当期純利益 (hitokabu atari tōki jun rieki): net income per share
        EarningsPerShareBasic => [r"^(基本的１株当たり当期利益|１株当たり当期純利益)$" /* kihonteki hitokabu atari tōki rieki, hitokabu atari tōki junrieki */, r"^基本每股盈餘合計$" /* jīběn měigǔ yíngyú héjì */, r"^基本每股盈餘$" /* jīběn měigǔ yíngyú */] @ ["EarningsPerShareBasic", "EarningsPerShareBasicAndDiluted", "ifrs-full_BasicEarningsLossPerShare", "jpigp_cor:BasicEarningsLossPerShareIFRS", "jpigp_cor:BasicAndDilutedEarningsLossPerShareIFRS", "jpcrp_cor:BasicEarningsLossPerShareIFRSSummaryOfBusinessResults", "jpcrp_cor:BasicEarningsLossPerShareSummaryOfBusinessResults"],
        // 希薄化後１株当たり当期利益 (kihakuka-go hitokabu atari tōki rieki): diluted earnings per share
        EarningsPerShareDiluted => [r"^希薄化後１株当たり当期利益$" /* kihakugo hitokabu atari tōki rieki */, r"^稀釋每股盈餘合計$" /* xīshì měigǔ yíngyú héjì */, r"^稀釋每股盈餘$" /* xīshì měigǔ yíngyú */] @ ["EarningsPerShareDiluted", "ifrs-full_DilutedEarningsLossPerShare", "jpigp_cor:DilutedEarningsLossPerShareIFRS", "jpcrp_cor:DilutedEarningsPerShareIFRSSummaryOfBusinessResults", "jpcrp_cor:DilutedEarningsPerShareSummaryOfBusinessResults"],
        // As stated on a filing's cover page, dated as of the cover (a few
        // weeks after the period ends): every class of common stock.
        SharesOutstanding @ ["dei_EntityCommonStockSharesOutstanding"],
        // Stockholders' equity over shares outstanding, as of each cover
        // page (see `equities::book_value_per_share`).
        BookValuePerShare,
        WeightedAverageSharesBasic @ ["WeightedAverageNumberOfSharesOutstandingBasic", "WeightedAverageNumberOfShareOutstandingBasicAndDiluted"],
        WeightedAverageSharesDiluted @ ["WeightedAverageNumberOfDilutedSharesOutstanding"],

        StockBasedCompensationExpense => [r"^Share-based compensation$", r"^Stock[- ]based compensation( expense)?( related to employees)?$", r"^Stock-based compensation$"] @ ["ShareBasedCompensation", "AllocatedShareBasedCompensationExpense", "ifrs-full_AdjustmentsForSharebasedPayments"],
        // 減価償却費及び償却費 (genka shōkyakuhi oyobi shōkyakuhi): depreciation and amortization
        // 減価償却費 (genka shōkyakuhi): depreciation
        DepreciationAndAmoritization => [r"^Depreciation and amortization$", r"^Depreciation(, amortization and impairment| and amortization)$", r"^減価償却費(及び償却費)?$" /* genka shōkyakuhi (oyobi shōkyakuhi) */] @ ["DepreciationDepletionAndAmortization", "DepreciationAmortizationAndAccretionNet", "DepreciationAndAmortization", "jpigp_cor:DepreciationAndAmortizationOpeCFIFRS", "jppfs_cor:DepreciationAndAmortizationOpeCF"],
        DeferredIncomeTaxes => [r"^Deferred income taxes$"],
        GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet => [r"^((\(Gains\) losses|Losses \(gains\)|Gains|Losses) (on|from) (non-marketable equity securities and publicly-held )?equity securities, net|(\(Gains\) losses|Losses \(gains\)|Losses) on investments in non-affiliat.*|Realized and unrealized \(gains\) losses on investments in non-affiliat.*|Gains on investments in non-affiliated entities and publicly-held equity.*)$"],
        Other => [r"^Others?$"],
        AccountsReceivable => [r"^Accounts receivable$"],
        ChangeInInventories => [r"^Inventor(y|ies)$", r"^Inventor(y|ies)( and operating lease vehicles)?$"] @ ["IncreaseDecreaseInInventories", "ifrs-full_AdjustmentsForDecreaseIncreaseInInventories"],
        PrepaidExpensesAndOtherAssets => [r"^Prepaid expenses and other assets$"],
        ChangeInAccountsPayable => [r"^Accounts payable$"] @ ["IncreaseDecreaseInAccountsPayable"],
        ChangeInAccruedAndOtherCurrentLiabilities,
        ChangeInOtherLongTermLiabilities => [r"^Other long-term liabilities$"],
        // 営業活動によるキャッシュ・フロー (eigyō katsudō ni yoru kyasshu furō): cash flows from operating activities
        NetCashProvidedByOperatingActivities => [r"^Net cash provided by operating activities$", r"^営業活動によるキャッシュ・フロー$" /* eigyō katsudō ni yoru kyasshu furō */, r"^營業活動之淨現金流入（流出）$" /* yíngyè huódòng zhī jìng xiànjīn liúrù (liúchū) */] @ ["NetCashProvidedByUsedInOperatingActivities", "NetCashProvidedByUsedInOperatingActivitiesContinuingOperations", "ifrs-full_CashFlowsFromUsedInOperatingActivities", "jpigp_cor:NetCashProvidedByUsedInOperatingActivitiesIFRS", "jppfs_cor:NetCashProvidedByUsedInOperatingActivities"],
        ProceedsFromMaturitiesOfMarketableSecurities => [r"^(Proceeds from (sales and )?maturities of (marketable( debt)?|debt) securities|Sales and maturities of marketable securities|Maturities of marketable securities)$"],
        ProceedsFromSalesOfMarketableSecurities => [r"^Proceeds from (the )?sales? of marketable( debt)? securities$"],
        ProceedsFromSalesOfNonMarketableEquitySecurities => [r"^Proceeds from (sales of non-marketable (equity )?securities|sales of investments in non-affiliated entities|sale of investment in non-affiliates)$"],
        PurchasesOfMarketableSecurities => [r"^Purchases? of (marketable( debt( and equity)?)?|debt) securities$"],
        // 有形固定資産の取得による支出 (yūkei kotei shisan no shutoku ni yoru shishutsu): purchase of property, plant and equipment
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => [r"^(Purchases related to property and equipment and intangible assets|Purchases? of property(,| and) equipment( and (intangible assets|intellectual property))?)$", r"^Purchases of property and equipment(,? excluding (finance|capital) leases(, net of sales)?)?$", r"^有形固定資産の取得による支出$" /* yūkei kotei shisan no shutoku ni yoru shishutsu */, r"^取得不動產、廠房及設備$" /* qǔdé bùdòngchǎn, chǎngfáng jí shèbèi */] @ ["PaymentsToAcquirePropertyPlantAndEquipment", "PaymentsToAcquireProductiveAssets", "ifrs-full_PurchaseOfPropertyPlantAndEquipmentClassifiedAsInvestingActivities", "jpigp_cor:PurchaseOfPropertyPlantAndEquipmentInvCFIFRS", "jppfs_cor:PurchaseOfPropertyPlantAndEquipmentInvCF"],
        PurchasesOfNonMarketableEquitySecurities => [r"^(Purchases of non-marketable (equity )?securities|Purchases of investments? in non-affiliat(es|ed entities)|Investments? in non\s*-?\s*affiliat(es|ed entities)( and other, net)?)$"],
        AcquisitionsNetOfCashAcquired => [r"^(Acquisitions?(, net of cash acquired( and other)?| of business(es)?(, net of cash( and cash equivalents| acquired)?)?)|Business acquisition|Purchase of certain assets from various businesses|Groq, Inc\.)$"] @ ["PaymentsToAcquireBusinessesNetOfCashAcquired", "PaymentsToAcquireBusinessesAndInterestInAffiliates", "PaymentsToAcquireBusinessesGross"],
        // 投資活動によるキャッシュ・フロー (tōshi katsudō ni yoru kyasshu furō): cash flows from investing activities
        NetCashUsedInInvestingActivities => [r"^Net cash used in investing activities$", r"^投資活動によるキャッシュ・フロー$" /* tōshi katsudō ni yoru kyasshu furō */, r"^投資活動之淨現金流入（流出）$" /* tóuzī huódòng zhī jìng xiànjīn liúrù (liúchū) */] @ ["NetCashProvidedByUsedInInvestingActivities", "NetCashProvidedByUsedInInvestingActivitiesContinuingOperations", "ifrs-full_CashFlowsFromUsedInInvestingActivities", "jpigp_cor:NetCashProvidedByUsedInInvestingActivitiesIFRS", "jppfs_cor:NetCashProvidedByUsedInInvestingActivities"],
        // 財務活動によるキャッシュ・フロー (zaimu katsudō ni yoru kyasshu furō): cash flows from financing activities
        NetCashUsedInFinancingActivities => [r"^Net cash used in financing activities$", r"^財務活動によるキャッシュ・フロー$" /* zaimu katsudō ni yoru kyasshu furō */, r"^籌資活動之淨現金流入（流出）$" /* chóuzī huódòng zhī jìng xiànjīn liúrù (liúchū) */] @ ["NetCashProvidedByUsedInFinancingActivities", "NetCashProvidedByUsedInFinancingActivitiesContinuingOperations", "ifrs-full_CashFlowsFromUsedInFinancingActivities", "jpigp_cor:NetCashProvidedByUsedInFinancingActivitiesIFRS", "jppfs_cor:NetCashProvidedByUsedInFinancingActivities"],
        ProceedsRelatedToEmployeeStockPlans => [r"^(Proceeds related to employee stock plans|Proceeds from issuance of common stock under employee stock plans|Common stock issued under employee stock plans|Net proceeds \(payments\) related to employee stock plans)$"],
        // 自己株式の取得による支出 (jiko kabushiki no shutoku ni yoru shishutsu): purchase of treasury shares
        PaymentsRelatedToRepurchasesOfCommonStock => [r"^Common stock repurchased$", r"^(Payments related to repurchases of common stock|Payments for (stock )?repurchases( of common stock)?|Stock repurchases?|Repurchase of common stock|Retirement of common stock)$", r"^自己株式の取得による支出$" /* jiko kabushiki no shutoku ni yoru shishutsu */, r"^庫藏股票買回成本$" /* kùcáng gǔpiào mǎihuí chéngběn */] @ ["PaymentsForRepurchaseOfCommonStock", "ifrs-full_PaymentsToAcquireOrRedeemEntitysShares", "jpigp_cor:PurchaseOfTreasurySharesFinCFIFRS", "jppfs_cor:PurchaseOfTreasuryStockFinCF"],
        PaymentsRelatedToEmployeeStockPlanTaxes => [r"^Payments related to (employee stock plan|tax on restricted stock units)( taxes)?$"],
        // 配当金の支払額 (haitōkin no shiharaigaku): dividends paid
        // 親会社の所有者への配当金の支払額 (oyagaisha no shoyūsha e no haitōkin no shiharaigaku): dividends paid to owners of the parent
        DividendsPaid => [r"^Dividends? paid$", r"^(親会社の所有者への)?配当金の支払額$" /* (oyagaisha no shoyūsha e no) haitōkin no shiharaigaku */, r"^發放現金股利$" /* fāfàng xiànjīn gǔlì */] @ ["PaymentsOfDividends", "PaymentsOfDividendsCommonStock", "ifrs-full_DividendsPaidClassifiedAsFinancingActivities", "jpigp_cor:DividendsPaidToOwnersOfParentFinCFIFRS", "jppfs_cor:CashDividendsPaidFinCF"],
        PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets => [r"^(Principal payments on property and equipment( and intangible assets?)?|Payments under capital lease(s| obligations)|Principal payments on capital leases)$"],
        RepaymentOfDebt => [r"^(Repayment of (debt|[Cc]onvertible [Nn]otes|convertible debt)|Redemption of convertible debenture|Payment of notes payable assumed from acquisition)$"],
        // 現金及び現金同等物の増減額 (genkin oyobi genkin dōtōbutsu no zōgengaku): net change in cash and cash equivalents
        ChangeInCashAndCashEquivalents => [r"^Change in cash and cash equivalents$", r"^現金及び現金同等物の増減額$" /* genkin oyobi genkin dōtōbutsu no zōgengaku */, r"^本期現金及約當現金增加（減少）數$" /* běnqī xiànjīn jí yuēdāng xiànjīn zēngjiā (jiǎnshǎo) shù */] @ ["CashAndCashEquivalentsPeriodIncreaseDecrease", "CashAndCashEquivalentsPeriodIncreaseDecreaseExcludingExchangeRateEffect", "CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalentsPeriodIncreaseDecreaseIncludingExchangeRateEffect", "CashCashEquivalentsRestrictedCashAndRestrictedCashEquivalentsPeriodIncreaseDecreaseExcludingExchangeRateEffect", "NetCashProvidedByUsedInContinuingOperations", "ifrs-full_IncreaseDecreaseInCashAndCashEquivalents", "jpigp_cor:NetIncreaseDecreaseInCashAndCashEquivalentsIFRS", "jppfs_cor:NetIncreaseDecreaseInCashAndCashEquivalents"],

        // From December 2026 each new item is named after the us-gaap
        // element that reports it, the canon (other taxonomies map onto
        // it), and goes last, so the wire's numbers for the others hold.
        RestrictedCashCurrent @ ["RestrictedCashCurrent"],
        RestrictedCashNoncurrent @ ["RestrictedCashNoncurrent"],
        // Notes and loans owed to the company, due after a year (Tesla's
        // MyPower customer notes).
        LongTermAccountsNotesAndLoansReceivableNetNoncurrent => [r"^MyPower customer notes receivable, net of current portion$"] @ ["LongTermAccountsNotesAndLoansReceivableNetNoncurrent"],
        // Equity securities at fair value through income (NVIDIA's
        // marketable equity securities).
        EquitySecuritiesFvNi => [r"^Marketable equity securities$"] @ ["EquitySecuritiesFvNi", "EquitySecuritiesFvNiCurrent"],
        // Subsidiaries' equity held by others: within equity
        // (noncontrolling interests), and redeemable, between liabilities
        // and equity (Tesla's, from SolarCity's funds).
        MinorityInterest => [r"^Noncontrolling interests in subsidiaries$"] @ ["MinorityInterest"],
        RedeemableNoncontrollingInterestEquityCarryingAmount => [r"^Redeemable noncontrolling interests in subsidiaries$"] @ ["RedeemableNoncontrollingInterestEquityCarryingAmount"],
        // The parent's own temporary equity: securities redeemable for cash
        // (Tesla's convertible notes, 2013-2019; its convertible preferred
        // before its IPO).
        TemporaryEquityCarryingAmountAttributableToParent @ ["TemporaryEquityCarryingAmountAttributableToParent"],
        // Operating expenses as software companies split them, selling
        // apart from administration (Cloudflare's, Okta's: their elements,
        // read by perl/elemental.pl), not one SG&A line.
        SellingAndMarketingExpense => [r"^Sales and marketing$", r"^Selling and marketing$"] @ ["SellingAndMarketingExpense"],
        GeneralAndAdministrativeExpense => [r"^General and administrative$"] @ ["GeneralAndAdministrativeExpense"],
        // Income from investments outside operations: what Cloudflare
        // prints as "Interest income" (its element is this one).
        InvestmentIncomeNonoperating @ ["InvestmentIncomeNonoperating"],
        // A gain (positive) or loss (negative) on paying debt off early or
        // exchanging it (convertible notes repurchased).
        GainsLossesOnExtinguishmentOfDebt => [r"^(Loss|Gain|Gain \(loss\)) on (early )?extinguishment of debt$"] @ ["GainsLossesOnExtinguishmentOfDebt"],
    }
}

impl Item {
    /// The item this one is a part of, for items read from a statement's
    /// segment sections: within a section named for one, only rows reporting
    /// the whole (revenue) report the part. Tesla's "Automotive Revenues"
    /// section also lists its cost of revenues, which is no revenue.
    pub fn part_of(&self) -> Option<Item> {
        use Item::*;
        match self {
            AutomotiveRevenue | FinancialServicesRevenue | RegulatoryCreditsRevenue => Some(Revenue),
            _ => None,
        }
    }

    /// What the item's values count: money in the column's currency, shares,
    /// or money per share. Each is scaled differently ("shares in Thousands,
    /// $ in Millions"), and only money adds up across periods.
    pub fn unit(&self) -> Unit {
        use Item::*;
        match self {
            EarningsPerShareBasic | EarningsPerShareDiluted | BookValuePerShare => Unit::PerShare,
            WeightedAverageSharesBasic | WeightedAverageSharesDiluted | SharesOutstanding => Unit::Shares,
            _ => Unit::Money,
        }
    }

    /// Items reported on the cash flow statement. Some share labels or
    /// elements with balance sheet and income statement items ("Inventories",
    /// "Net income"), so each statement only reports its own.
    pub fn is_cash_flow(&self) -> bool {
        use Item::*;
        matches!(self,
            StockBasedCompensationExpense | DepreciationAndAmoritization | DeferredIncomeTaxes
            | GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet | Other
            | AccountsReceivable | ChangeInInventories | PrepaidExpensesAndOtherAssets
            | ChangeInAccountsPayable | ChangeInAccruedAndOtherCurrentLiabilities
            | ChangeInOtherLongTermLiabilities | NetCashProvidedByOperatingActivities
            | ProceedsFromMaturitiesOfMarketableSecurities | ProceedsFromSalesOfMarketableSecurities
            | ProceedsFromSalesOfNonMarketableEquitySecurities | PurchasesOfMarketableSecurities
            | PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets
            | PurchasesOfNonMarketableEquitySecurities | AcquisitionsNetOfCashAcquired
            | NetCashUsedInInvestingActivities | NetCashUsedInFinancingActivities
            | ProceedsRelatedToEmployeeStockPlans | PaymentsRelatedToRepurchasesOfCommonStock
            | PaymentsRelatedToEmployeeStockPlanTaxes | DividendsPaid
            | PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets | RepaymentOfDebt
            | ChangeInCashAndCashEquivalents)
    }
}

#[derive(Debug)]
pub enum ItemError {
    ItemNotFound,
}

impl Display for ItemError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Reported {
    pub ticker: crate::Ticker,
    pub date: chrono::NaiveDate,
    pub p: crate::Period,
    pub item: Item,
    pub currency: crate::Currency,
    pub val: f64,
    /// The filing it was read from, when known: what lets a store keep the
    /// original and a later restatement side by side.
    pub filing: Option<Filed>,
    /// Computed rather than read (a fourth quarter as the year less nine
    /// months, book value per share); `filing` is the one it was computed from.
    pub derived: bool,
}

/// Where a filing came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Source {
    Edgar,
    Edinet,
    /// Taiwan's Market Observation Post System.
    Mops,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Edgar => "edgar",
            Source::Edinet => "edinet",
            Source::Mops => "mops",
        }
    }
}

/// A source by its name ("edgar", "edinet", "mops"), as `as_str` writes it.
impl FromStr for Source {
    type Err = String;

    fn from_str(s: &str) -> Result<Source, String> {
        [Source::Edgar, Source::Edinet, Source::Mops].into_iter()
            .find(|source| source.as_str() == s)
            .ok_or_else(|| format!("no source {} (edgar, edinet or mops)", s))
    }
}

/// A filing as filed: EDGAR's accession number or EDINET's docID, and the
/// day the market learned of it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub struct Filed {
    pub accession: String,
    pub filed: chrono::NaiveDate,
    pub source: Source,
    /// 10-K, 10-Q, 20-F; EDINET's docTypeCode (120, 140, 160 ...).
    pub form: String,
    /// The period the filing reports on.
    pub period_end: Option<chrono::NaiveDate>,
}


impl Item {
    /// The item's labels as one regex (each alternative kept whole), where
    /// it has any.
    pub fn label(&self) -> Option<String> {
        match self.labels() {
            [] => None,
            [one] => Some(one.to_string()),
            many => Some(many.iter().map(|l| format!("(?:{l})")).collect::<Vec<_>>().join("|")),
        }
    }

    /// The item an XBRL element reports, and its rank among the item's
    /// elements (0 the most inclusive); us-gaap's elements with or without
    /// their "us-gaap_" prefix.
    pub fn tagged(tag: &str) -> Option<(Item, usize)> {
        use std::collections::HashMap;
        use std::sync::LazyLock;
        static BY_TAG: LazyLock<HashMap<&'static str, (Item, usize)>> = LazyLock::new(|| {
            Item::ALL.iter().flat_map(|&item| item.tags().iter().enumerate().map(move |(rank, &tag)| (tag, (item, rank)))).collect()
        });
        BY_TAG.get(tag.strip_prefix("us-gaap_").unwrap_or(tag)).copied()
    }

    /// The items a printed label reports: each whose label regexes match it
    /// (ignoring case and the label's surrounding space), in the items'
    /// order. A wording can be several items' ("Accounts payable": the
    /// balance sheet's, and its change on the cash flows): the statement
    /// it's printed on picks among them.
    pub fn labelled(label: &str) -> Vec<Item> {
        Item::ranked(label).into_iter().map(|(item, _)| item).collect()
    }

    /// Item::labelled, each with its rank: which of its label regexes
    /// matched, the first 0. Where two lines of one statement report an
    /// item, the lower rank is it (MOPS: a total over the line it
    /// totals); wordings of equal rank are one regex.
    pub fn ranked(label: &str) -> Vec<(Item, usize)> {
        use std::sync::LazyLock;
        static BY_LABEL: LazyLock<Vec<(Item, Vec<regex::Regex>)>> = LazyLock::new(|| {
            Item::ALL.iter().map(|&item| {
                (item, item.labels().iter().map(|l| regex::Regex::new(&format!("(?i){l}")).unwrap_or_else(|e| panic!("{item:?}: {e}"))).collect())
            }).collect()
        });
        let l = label.trim();
        BY_LABEL.iter().filter_map(|(item, res)| res.iter().position(|re| re.is_match(l)).map(|rank| (*item, rank))).collect()
    }
}

/// Perl's copy of the items' labels (perl/Items.pm): generated from the
/// items! macro, the one source, by
/// `cargo run -p equities --example items_pm > equities/perl/Items.pm`.
pub fn perl_module() -> String {
    let mut out = String::from(
        "package Items;\n# Generated from lib's equities::item (items!): the regex each item's\n\
         # printed label matches. Regenerate rather than edit:\n\
         #     cargo run -p equities --example items_pm > equities/perl/Items.pm\n\
         use strict;\nuse warnings;\n\nour %LABEL = (\n",
    );
    for item in Item::ALL {
        if let Some(label) = item.label() {
            out.push_str(&format!("    {:?} => q{{{label}}},\n", item));
        }
    }
    out.push_str(");\n\n# The item each XBRL tag is (a us-gaap element by its bare name: \"OperatingIncomeLoss\";\n# another taxonomy's with its prefix), as the items' tags say.\nour %ITEM_OF_TAG = (\n");
    for item in Item::ALL {
        for tag in item.tags() {
            out.push_str(&format!("    q{{{tag}}} => q{{{:?}}},\n", item));
        }
    }
    out.push_str(");\n\n# The label regex of the item NAME, or undef.\nsub label { $LABEL{$_[0]} }\n\n1;\n");
    out
}

#[cfg(test)]
mod label_tests {
    use super::*;

    /// Each item's label is a regex Rust's regex crate takes (Perl's takes
    /// a superset), and wordings the sources print read their items, each
    /// the first of its statement's: the US filings' and Japan's.
    #[test]
    fn labels_compile_and_read_the_sources_wordings() {
        assert!(Item::labelled("").is_empty());
        let wordings = [
            ("Total net sales", Item::Revenue),
            ("Total revenues", Item::Revenue),
            ("Net (loss) income", Item::NetIncome),
            ("Income (loss) before income taxes", Item::IncomeBeforeIncomeTax),
            ("Other non-current liabilities", Item::OtherLongTermLiabilities),
            ("Accounts payable", Item::AccountsPayable),
            ("Accounts receivable", Item::AccountsReceivable),
            ("Total noninterest revenue", Item::NoninterestIncome),
            ("Gains on non-marketable equity securities and publicly-held equity securities, net",
             Item::GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet),
            ("売上高", Item::Revenue),                          // uriagedaka
            ("税金等調整前当期純利益", Item::IncomeBeforeIncomeTax), // zeikintō chōseimae tōki junrieki
            ("固定負債", Item::TotalNonCurrentLiabilities),       // kotei fusai
            ("配当金の支払額", Item::DividendsPaid),              // haitōkin no shiharaigaku
        ];
        for (wording, item) in wordings {
            let first = Item::labelled(wording).into_iter().find(|i| i.is_cash_flow() == item.is_cash_flow());
            assert_eq!(first, Some(item), "{wording}");
        }
    }

    /// perl/Items.pm is the macro's.
    #[test]
    fn perls_copy_is_current() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/perl/Items.pm");
        assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), perl_module(),
                   "regenerate: cargo run -p equities --example items_pm > equities/perl/Items.pm");
    }
}

#[cfg(test)]
mod tag_tests {
    use super::*;

    /// Each element reports one item.
    #[test]
    fn each_element_reports_one_item() {
        let mut seen = std::collections::HashSet::new();
        for item in Item::ALL {
            for tag in item.tags() { assert!(seen.insert(*tag), "{tag} listed twice") }
        }
        assert!(seen.len() >= 240, "{}", seen.len());
    }
}

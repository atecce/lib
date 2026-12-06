use std::fmt::Display;
use std::str::FromStr;

macro_rules! items {
    (
        pub enum $item:ident {
            $(
                $variant:ident $(=> [$($alias:literal),*])?
            ),* $(,)?
        }
    ) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, serde::Serialize, uniffi::Enum)]
        pub enum $item {
            $($variant),*
        }

        impl $item {
            /// Every item. Which XBRL elements report each is the sources'
            /// (sources::edgar::elements, sources::edinet::elements).
            pub const ALL: [$item; 98] = [
                $($item::$variant,)*
            ];
        }

        impl FromStr for $item {
            type Err = ItemError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let trimmed = s.trim();
                $(
                    $(
                        $(
                            if trimmed.eq_ignore_ascii_case($alias) {
                                return Ok($item::$variant);
                            }
                        )+
                    )?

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
        CashAndCashEquivalents => ["Cash and cash equivalents", "Cash and Cash Equivalents", "現金及び現金同等物"],
        // TODO(atec): Short-term investments
        MarketableSecurities => ["Marketable securities", "Short-term investments", "Marketable Securities", "Marketable debt securities", "Short-term marketable securities"],
        // 営業債権及びその他の債権 (eigyō saiken oyobi sonota no saiken): trade and other receivables
        // 受取手形及び売掛金 (uketori tegata oyobi urikakekin): notes and accounts receivable
        AccountsReceivableNet => ["Accounts receivable, net", "Accounts Receivable, Net", "営業債権及びその他の債権", "受取手形及び売掛金"],
        VendorNonTradeReceivables => ["Vendor non-trade receivables"],
        // 棚卸資産 (tanaoroshi shisan): inventories
        Inventories => ["Inventories", "Inventory", "棚卸資産"],
        PrepaidExpensesAndOtherCurrentAssets => ["Prepaid expenses and other current assets", "Prepaid Expenses and Other Current Assets"],
        OtherCurrentAssets => ["Other current assets"],
        // 流動資産 (ryūdō shisan): current assets
        // 流動資産合計 (ryūdō shisan gōkei): total current assets
        TotalCurrentAssets => ["Total current assets", "Total Current Assets", "流動資産", "流動資産合計"],

        OperatingLeaseVehiclesNet => ["Operating lease vehicles, net", "Operating Lease Vehicles [Member]", "Equipment on operating leases"],
        // A car maker's lending arm: loans and leases to buyers and dealers
        // (金融事業, kin'yū jigyō, financial services, in Japanese filings).
        FinanceReceivablesCurrent,
        FinanceReceivablesNonCurrent,
        SolarEnergySystemsNet => ["Solar energy systems, net", "Solar Energy Systems [Member]"],

        // 有形固定資産 (yūkei kotei shisan): property, plant and equipment
        PropertyAndEquipmentNet => ["Property and equipment, net", "Property, plant and equipment, net", "Property and Equipment, Net", "有形固定資産"],
        OperatingLeaseAssets => ["Operating lease assets", "Operating lease right-of-use assets", "Operating Lease Assets"],
        // のれん (noren): goodwill (literally the shop curtain)
        Goodwill => ["Goodwill", "のれん"],
        DigitalAssets => ["Digital assets"],
        // 無形資産 (mukei shisan): intangible assets
        IntangibleAssetsNet => ["Intangible assets, net", "Intangible Assets, Net", "無形資産"],
        // 繰延税金資産 (kurinobe zeikin shisan): deferred tax assets
        DeferredIncomeTaxAssets => ["Deferred income tax assets", "Deferred tax assets", "Deferred Income Tax Assets", "繰延税金資産"],
        // TODO(atec): Digital assets, net
        NonMarketableEquitySecurities => ["Non-marketable equity securities", "Digital assets, net", "Non-Marketable Equity Securities"],
        OtherAssets => ["Other assets", "Other non-current assets", "Other Assets"],
        // 非流動資産 (hi-ryūdō shisan): non-current assets
        // 固定資産 (kotei shisan): fixed assets
        TotalNonCurrentAssets => ["Total non-current assets", "非流動資産", "固定資産"],

        // 資産合計 (shisan gōkei): total assets
        // 総資産 (sō shisan): total assets
        TotalAssets => ["Total assets", "Total Assets", "資産合計", "総資産"],

        // 営業債務及びその他の債務 (eigyō saimu oyobi sonota no saimu): trade and other payables
        // 支払手形及び買掛金 (shiharai tegata oyobi kaikakekin): notes and accounts payable
        AccountsPayable => ["Accounts payable", "Accounts Payable", "営業債務及びその他の債務", "支払手形及び買掛金"],
        AccruedAndOtherCurrentLiabilities => ["Accrued and other current liabilities", "Accrued liabilities and other", "Accrued and Other Current Liabilities"],
        DeferredRevenue => ["Deferred revenue"],
        // TODO(atec): Current portion of debt and finance leases
        ShortTermDebt => ["Short-term debt", "Current portion of debt and finance leases", "Short-Term Debt"],
        CommercialPaper => ["Commercial paper"],
        TermDebt => ["Term debt"],
        OtherCurrentLiabilities => ["Other current liabilities"],
        // 流動負債 (ryūdō fusai): current liabilities
        // 流動負債合計 (ryūdō fusai gōkei): total current liabilities
        TotalCurrentLiabilities => ["Total current liabilities", "Total Current Liabilities", "流動負債", "流動負債合計"],
        LongTermDebt => ["Long-term debt", "Long-Term Debt"],
        DebtAndFinanceLeasesNetOfCurrentPortion => ["Debt and finance leases, net of current portion"],
        DeferredRevenueNetOfCurrentPortion => ["Deferred revenue, net of current portion"],
        LongTermOperatingLeaseLiabilities => ["Long-term operating lease liabilities", "Long-Term Operating Lease Liabilities"],
        OtherLongTermLiabilities => ["Other long-term liabilities", "Other Long-Term Liabilities"],
        OtherNonCurrentLiabilities => ["Other non-current liabilities"],
        // 非流動負債 (hi-ryūdō fusai): non-current liabilities
        // 固定負債 (kotei fusai): fixed liabilities
        TotalNonCurrentLiabilities => ["Total non-current liabilities", "非流動負債", "固定負債"],

        // 負債合計 (fusai gōkei): total liabilities
        TotalLiabilities => ["Total liabilities", "Total Liabilities", "負債合計"],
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
        StockholdersEquity => ["親会社の所有者に帰属する持分", "純資産合計"],

        // 売上高 (uriagedaka): net sales
        // 売上収益 (uriage shūeki): revenue
        // 営業収益 (eigyō shūeki): operating revenue: banks, brokers, utilities
        // Parts of revenue, from a statement's segment sections (see
        // `Item::part_of`): a car maker's vehicles against its lending arm.
        // Sections are named by member ("Automotive Revenues", "Automotive");
        // a name that is one company's own (its lending arm's) is its
        // module's `label` (company::label_item).
        AutomotiveRevenue => ["Automotive Revenues", "Total automotive revenues", "Automotive"],
        // 金融事業 (kin'yū jigyō): financial services.
        FinancialServicesRevenue => ["Financial services", "Financial Services", "金融事業"],
        // Emission credits sold to other car makers.
        RegulatoryCreditsRevenue => ["Automotive regulatory credits"],
        // The last four elements are other kinds of total: a bank's "total net
        // revenues", contract revenue including taxes collected (only on a row
        // that says revenue: see filing::row_item), a utility's regulated and
        // unregulated operating revenue, and an older services total. Last, so
        // a statement's usual total still outranks them. Which companies use
        // them is said in their own modules (gs). Banks that show no total
        // (net interest income and non-interest income apart) have none.
        Revenue => ["Revenue", "Revenues", "Total revenues", "Total Revenues", "Net sales", "Total net sales", "売上高", "売上収益", "営業収益"],
        // 売上原価 (uriage genka): cost of sales
        // A bank's two kinds of income; their sum is its revenue where it
        // prints no total (derive_bank_revenue).
        NetInterestIncome => ["Net interest income", "Net Interest Income"],
        NoninterestIncome => ["Total noninterest income", "Noninterest income", "Total non-interest income", "Total noninterest revenue"],
        CostOfRevenue => ["Cost of revenue", "Cost of revenues", "Total cost of revenue", "Total cost of revenues", "Total Cost of Revenue", "Total Cost of Revenues", "Cost of sales", "Total cost of sales", "売上原価"],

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
        GrossProfit => ["Gross profit", "Gross Profit", "Total gross profit", "Total Gross Profit", "売上総利益"],

        ResearchAndDevelopment => ["Research and development", "Research and Development"],
        // 販売費及び一般管理費 (hanbaihi oyobi ippan kanrihi): selling, general and administrative expenses
        SalesGeneralAndAdministrative => ["Sales, general and administrative", "Selling, general and administrative", "Sales, General and Administrative", "販売費及び一般管理費"],
        RestructuringAndOther => ["Restructuring and other"],
        TotalOperatingExpenses => ["Total operating expenses", "Total Operating Expenses"],
        // 営業利益 (eigyō rieki): operating income
        OperatingIncome => ["Operating income", "Income from operations", "Operating Income", "Income (loss) from operations", "営業利益"],
        // 経常利益 (keijō rieki): ordinary income, operating income plus
        // non-operating gains and losses, before extraordinary items. Japan's
        // headline profit; US GAAP and IFRS have no such line.
        OrdinaryIncome => ["経常利益", "Ordinary income"],

        InterestIncome => ["Interest income", "Interest Income"],
        InterestExpense => ["Interest expense", "Interest Expense"],
        OtherIncomeNet => ["Other income, net", "Other income (expense), net", "Other (expense) income, net", "Other Income, Net", "Other expense, net"],
        TotalOtherIncomeNet => ["Total other income, net", "Total Other Income, Net"],
        // 税引前利益 (zeibikimae rieki): profit before tax
        // 税金等調整前当期純利益 (zeikin-tō chōsei-mae tōki jun rieki): income before income taxes
        IncomeBeforeIncomeTax => ["Income before income tax", "Income before income taxes", "Income Before Income Tax", "Income (loss) before income taxes", "税引前利益", "税金等調整前当期純利益"],

        // 法人所得税費用 (hōjin shotokuzei hiyō): income tax expense
        // 法人税等合計 (hōjinzei-tō gōkei): total income taxes
        IncomeTaxExpense => ["Income tax expense", "Provision for income taxes", "Provision for (benefit from) income taxes", "Income Tax Expense", "法人所得税費用", "法人税等合計"],
        // 当期利益 (tōki rieki): profit for the period
        // 当期純利益 (tōki jun rieki): net income for the period
        // 親会社株主に帰属する当期純利益 (oyagaisha kabunushi ni kizoku suru tōki jun rieki): net income attributable to owners of the parent
        // Net income as the standards define it: the parent's (us-gaap
        // NetIncomeLoss, IFRS's attributable to owners of the parent), what
        // EPS and return on equity are about. Available to common
        // stockholders (after preferred dividends) only where that isn't
        // tagged; the consolidated figure (ProfitLoss, below) where neither
        // is (derive_net_income).
        NetIncome => ["Net income", "Net income (loss)", "Net (loss) income", "Net loss", "親会社株主に帰属する当期純利益"],
        // 当期利益 (tōki rieki), 当期純利益: profit for the period, all owners.
        // The consolidated figure, minority interests included.
        ProfitLoss => ["当期利益", "当期純利益"],

        // Per share and share counts, for valuation (market cap, P/E). Read
        // by tag only: their labels ("Basic", "Diluted") say nothing alone.
        // 基本的１株当たり当期利益 (kihonteki hitokabu atari tōki rieki): basic earnings per share
        // １株当たり当期純利益 (hitokabu atari tōki jun rieki): net income per share
        EarningsPerShareBasic => ["基本的１株当たり当期利益", "１株当たり当期純利益"],
        // 希薄化後１株当たり当期利益 (kihakuka-go hitokabu atari tōki rieki): diluted earnings per share
        EarningsPerShareDiluted => ["希薄化後１株当たり当期利益"],
        // As stated on a filing's cover page, dated as of the cover (a few
        // weeks after the period ends): every class of common stock.
        SharesOutstanding,
        // Stockholders' equity over shares outstanding, as of each cover
        // page (see `equities::book_value_per_share`).
        BookValuePerShare,
        WeightedAverageSharesBasic,
        WeightedAverageSharesDiluted,

        StockBasedCompensationExpense => ["Stock-based compensation expense"],
        // 減価償却費及び償却費 (genka shōkyakuhi oyobi shōkyakuhi): depreciation and amortization
        // 減価償却費 (genka shōkyakuhi): depreciation
        DepreciationAndAmoritization => ["Depreciation and amortization", "減価償却費及び償却費", "減価償却費"],
        DeferredIncomeTaxes => ["Deferred income taxes"],
        GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet => ["securities, net"],
        Other,
        AccountsReceivable => ["Accounts receivable"],
        ChangeInInventories,
        PrepaidExpensesAndOtherAssets => ["Prepaid expenses and other assets"],
        ChangeInAccountsPayable,
        ChangeInAccruedAndOtherCurrentLiabilities,
        ChangeInOtherLongTermLiabilities,
        // 営業活動によるキャッシュ・フロー (eigyō katsudō ni yoru kyasshu furō): cash flows from operating activities
        NetCashProvidedByOperatingActivities => ["Net cash provided by operating activities", "営業活動によるキャッシュ・フロー"],
        ProceedsFromMaturitiesOfMarketableSecurities => ["Proceeds from maturities of marketable securities"],
        ProceedsFromSalesOfMarketableSecurities => ["Proceeds from sales of marketable securities"],
        ProceedsFromSalesOfNonMarketableEquitySecurities => ["Proceeds from sales of non-marketable equity securities"],
        PurchasesOfMarketableSecurities => ["Purchases of marketable securities"],
        // 有形固定資産の取得による支出 (yūkei kotei shisan no shutoku ni yoru shishutsu): purchase of property, plant and equipment
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets => ["Purchases related to property and equipment and intangible assets", "有形固定資産の取得による支出"],
        PurchasesOfNonMarketableEquitySecurities => ["Purchases of non-marketable equity securities"],
        AcquisitionsNetOfCashAcquired => ["Acquisitions, net of cash acquired"],
        // 投資活動によるキャッシュ・フロー (tōshi katsudō ni yoru kyasshu furō): cash flows from investing activities
        NetCashUsedInInvestingActivities => ["Net cash used in investing activities", "投資活動によるキャッシュ・フロー"],
        // 財務活動によるキャッシュ・フロー (zaimu katsudō ni yoru kyasshu furō): cash flows from financing activities
        NetCashUsedInFinancingActivities => ["Net cash used in financing activities", "財務活動によるキャッシュ・フロー"],
        ProceedsRelatedToEmployeeStockPlans => ["Proceeds related to employee stock plans"],
        // 自己株式の取得による支出 (jiko kabushiki no shutoku ni yoru shishutsu): purchase of treasury shares
        PaymentsRelatedToRepurchasesOfCommonStock => ["Payments related to repurchases of common stock", "自己株式の取得による支出"],
        PaymentsRelatedToEmployeeStockPlanTaxes => ["Payments related to employee stock plan taxes"],
        // 配当金の支払額 (haitōkin no shiharaigaku): dividends paid
        // 親会社の所有者への配当金の支払額 (oyagaisha no shoyūsha e no haitōkin no shiharaigaku): dividends paid to owners of the parent
        DividendsPaid => ["Dividends paid", "配当金の支払額", "親会社の所有者への配当金の支払額"],
        PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets => ["Principal payments on property and equipment and intangible assets"],
        RepaymentOfDebt => ["Repayment of debt"],
        // 現金及び現金同等物の増減額 (genkin oyobi genkin dōtōbutsu no zōgengaku): net change in cash and cash equivalents
        ChangeInCashAndCashEquivalents => ["Change in cash and cash equivalents", "現金及び現金同等物の増減額"],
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


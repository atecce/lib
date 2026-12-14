use std::fmt::Display;
use std::str::FromStr;

// The items, each by its canonical name, and (= r"...") the regex the
// labels a filing's tables print for it match: its wordings over the
// years and across companies, the canon the specs name it by
// (perl/Items.pm, generated from here). Which XBRL elements report each
// are the sources' (sources::edgar::elements, sources::edinet::elements);
// the sources' literal labels (sources::edgar::labels...) match these.
macro_rules! items {
    (@label $label:literal) => { Some($label) };
    (@label) => { None };
    (
        pub enum $item:ident {
            $($variant:ident $(= $label:literal)?),* $(,)?
        }
    ) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, serde::Serialize, uniffi::Enum)]
        pub enum $item {
            $($variant),*
        }

        impl $item {
            /// Every item.
            pub const ALL: [$item; 105] = [
                $($item::$variant,)*
            ];

            /// The regex (Perl's and Rust's alike) a filing's printed label
            /// for the item matches, where it has one: every wording of it
            /// seen, across companies and years.
            pub fn label(&self) -> Option<&'static str> {
                match self {
                    $($item::$variant => items!(@label $($label)?),)*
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
        CashAndCashEquivalents = r"^Cash and cash equivalents$",
        // TODO(atec): Short-term investments
        MarketableSecurities = r"^(Marketable (debt )?securities|Short-term (investments|marketable securities))$",
        // 営業債権及びその他の債権 (eigyō saiken oyobi sonota no saiken): trade and other receivables
        // 受取手形及び売掛金 (uketori tegata oyobi urikakekin): notes and accounts receivable
        AccountsReceivableNet = r"^Accounts receivable(, net|, less allowances.*)?$",
        VendorNonTradeReceivables = r"^Vendor non-trade receivables$",
        // 棚卸資産 (tanaoroshi shisan): inventories
        Inventories = r"^Inventor(y|ies)(, net)?$",
        PrepaidExpensesAndOtherCurrentAssets = r"^Prepaid expenses and other( current assets)?$",
        OtherCurrentAssets = r"^Other current assets$",
        // 流動資産 (ryūdō shisan): current assets
        // 流動資産合計 (ryūdō shisan gōkei): total current assets
        TotalCurrentAssets = r"^Total current assets$",

        OperatingLeaseVehiclesNet = r"^(Operating lease vehicles, net|Equipment on operating leases)$",
        // A car maker's lending arm: loans and leases to buyers and dealers
        // (金融事業, kin'yū jigyō, financial services, in Japanese filings).
        FinanceReceivablesCurrent,
        FinanceReceivablesNonCurrent,
        SolarEnergySystemsNet = r"^(Solar energy systems,( leased and to be leased,)?|Energy generation and storage systems,) net$",

        // 有形固定資産 (yūkei kotei shisan): property, plant and equipment
        PropertyAndEquipmentNet = r"^Property(, plant)? and equipment, net$",
        OperatingLeaseAssets = r"^Operating lease (right-of-use )?assets$",
        // のれん (noren): goodwill (literally the shop curtain)
        Goodwill = r"^Goodwill$",
        DigitalAssets = r"^Digital assets(, net)?$",
        // 無形資産 (mukei shisan): intangible assets
        IntangibleAssetsNet = r"^Intangible assets, net$",
        // 繰延税金資産 (kurinobe zeikin shisan): deferred tax assets
        DeferredIncomeTaxAssets = r"^Deferred (tax assets|[Ii]ncome [Tt]ax(es| assets)(, non-current)?)$",
        // TODO(atec): Digital assets, net
        NonMarketableEquitySecurities,
        OtherAssets = r"^(Other (non-current )?assets|Deposits and other assets)$",
        // 非流動資産 (hi-ryūdō shisan): non-current assets
        // 固定資産 (kotei shisan): fixed assets
        TotalNonCurrentAssets,

        // 資産合計 (shisan gōkei): total assets
        // 総資産 (sō shisan): total assets
        TotalAssets = r"^Total assets$",

        // 営業債務及びその他の債務 (eigyō saimu oyobi sonota no saimu): trade and other payables
        // 支払手形及び買掛金 (shiharai tegata oyobi kaikakekin): notes and accounts payable
        AccountsPayable = r"^Accounts payable$",
        AccruedAndOtherCurrentLiabilities = r"^Accrued (and other current liabilities|liabilities( and other( current liabilities)?)?)$",
        DeferredRevenue = r"^Deferred revenue$",
        // TODO(atec): Current portion of debt and finance leases
        ShortTermDebt = r"^((Convertible )?[Ss]hort-term debt|Convertible debt, short-term|Current portion of (long-term )?debt and (finance|capital) leases)$",
        CommercialPaper = r"^Commercial paper( and repurchase agreements?)?$",
        TermDebt,
        OtherCurrentLiabilities = r"^Other current liabilities$",
        // 流動負債 (ryūdō fusai): current liabilities
        // 流動負債合計 (ryūdō fusai gōkei): total current liabilities
        TotalCurrentLiabilities = r"^Total current liabilities$",
        LongTermDebt = r"^Long-term debt$",
        DebtAndFinanceLeasesNetOfCurrentPortion = r"^(Long-term )?[Dd]ebt and (finance|capital) leases, net of current portion$",
        DeferredRevenueNetOfCurrentPortion = r"^Deferred revenue, (net of|less) current portion$",
        LongTermOperatingLeaseLiabilities = r"^Long-term operating lease liabilities$",
        OtherLongTermLiabilities = r"^(Other (long-term|non-current) liabilities|Long-term liabilities|Deferred tax and other long-term liabilities)$",
        OtherNonCurrentLiabilities,
        // 非流動負債 (hi-ryūdō fusai): non-current liabilities
        // 固定負債 (kotei fusai): fixed liabilities
        TotalNonCurrentLiabilities,

        // 負債合計 (fusai gōkei): total liabilities
        TotalLiabilities = r"^Total liabilities$",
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
        StockholdersEquity = r"^Total (stock|share)holders' (equity|deficit)( \(deficit\))?$",

        // 売上高 (uriagedaka): net sales
        // 売上収益 (uriage shūeki): revenue
        // 営業収益 (eigyō shūeki): operating revenue: banks, brokers, utilities
        // Parts of revenue, from a statement's segment sections (see
        // `Item::part_of`): a car maker's vehicles against its lending arm.
        // Sections are named by member ("Automotive Revenues", "Automotive");
        // a name that is one company's own (its lending arm's) is its
        // module's `label` (sources::edgar::labels::label_item, sources::edinet::labels::label_item).
        AutomotiveRevenue,
        // 金融事業 (kin'yū jigyō): financial services.
        FinancialServicesRevenue,
        // Emission credits sold to other car makers.
        RegulatoryCreditsRevenue,
        // The last four elements are other kinds of total: a bank's "total net
        // revenues", contract revenue including taxes collected (only on a row
        // that says revenue: see filing::row_item), a utility's regulated and
        // unregulated operating revenue, and an older services total. Last, so
        // a statement's usual total still outranks them. Which companies use
        // them is said in their own modules (gs). Banks that show no total
        // (net interest income and non-interest income apart) have none.
        Revenue,
        // 売上原価 (uriage genka): cost of sales
        // A bank's two kinds of income; their sum is its revenue where it
        // prints no total (derive_bank_revenue).
        NetInterestIncome,
        NoninterestIncome,
        CostOfRevenue,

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
        GrossProfit,

        ResearchAndDevelopment,
        // 販売費及び一般管理費 (hanbaihi oyobi ippan kanrihi): selling, general and administrative expenses
        SalesGeneralAndAdministrative,
        RestructuringAndOther,
        TotalOperatingExpenses,
        // 営業利益 (eigyō rieki): operating income
        OperatingIncome,
        // 経常利益 (keijō rieki): ordinary income, operating income plus
        // non-operating gains and losses, before extraordinary items. Japan's
        // headline profit; US GAAP and IFRS have no such line.
        OrdinaryIncome,

        InterestIncome,
        InterestExpense,
        OtherIncomeNet,
        TotalOtherIncomeNet,
        // 税引前利益 (zeibikimae rieki): profit before tax
        // 税金等調整前当期純利益 (zeikin-tō chōsei-mae tōki jun rieki): income before income taxes
        IncomeBeforeIncomeTax,

        // 法人所得税費用 (hōjin shotokuzei hiyō): income tax expense
        // 法人税等合計 (hōjinzei-tō gōkei): total income taxes
        IncomeTaxExpense,
        // 当期利益 (tōki rieki): profit for the period
        // 当期純利益 (tōki jun rieki): net income for the period
        // 親会社株主に帰属する当期純利益 (oyagaisha kabunushi ni kizoku suru tōki jun rieki): net income attributable to owners of the parent
        // Net income as the standards define it: the parent's (us-gaap
        // NetIncomeLoss, IFRS's attributable to owners of the parent), what
        // EPS and return on equity are about. Available to common
        // stockholders (after preferred dividends) only where that isn't
        // tagged; the consolidated figure (ProfitLoss, below) where neither
        // is (derive_net_income).
        NetIncome,
        // 当期利益 (tōki rieki), 当期純利益: profit for the period, all owners.
        // The consolidated figure, minority interests included.
        ProfitLoss,

        // Per share and share counts, for valuation (market cap, P/E). Read
        // by tag only: their labels ("Basic", "Diluted") say nothing alone.
        // 基本的１株当たり当期利益 (kihonteki hitokabu atari tōki rieki): basic earnings per share
        // １株当たり当期純利益 (hitokabu atari tōki jun rieki): net income per share
        EarningsPerShareBasic,
        // 希薄化後１株当たり当期利益 (kihakuka-go hitokabu atari tōki rieki): diluted earnings per share
        EarningsPerShareDiluted,
        // As stated on a filing's cover page, dated as of the cover (a few
        // weeks after the period ends): every class of common stock.
        SharesOutstanding,
        // Stockholders' equity over shares outstanding, as of each cover
        // page (see `equities::book_value_per_share`).
        BookValuePerShare,
        WeightedAverageSharesBasic,
        WeightedAverageSharesDiluted,

        StockBasedCompensationExpense,
        // 減価償却費及び償却費 (genka shōkyakuhi oyobi shōkyakuhi): depreciation and amortization
        // 減価償却費 (genka shōkyakuhi): depreciation
        DepreciationAndAmoritization,
        DeferredIncomeTaxes,
        GainsOnNonMarketableEquitySecuritiesAndPubliclyHeldSecuritiesNet,
        Other,
        AccountsReceivable,
        ChangeInInventories,
        PrepaidExpensesAndOtherAssets,
        ChangeInAccountsPayable,
        ChangeInAccruedAndOtherCurrentLiabilities,
        ChangeInOtherLongTermLiabilities,
        // 営業活動によるキャッシュ・フロー (eigyō katsudō ni yoru kyasshu furō): cash flows from operating activities
        NetCashProvidedByOperatingActivities,
        ProceedsFromMaturitiesOfMarketableSecurities,
        ProceedsFromSalesOfMarketableSecurities,
        ProceedsFromSalesOfNonMarketableEquitySecurities,
        PurchasesOfMarketableSecurities,
        // 有形固定資産の取得による支出 (yūkei kotei shisan no shutoku ni yoru shishutsu): purchase of property, plant and equipment
        PurchasesRelatedToPropertyAndEquipmentAndIntangibleAssets,
        PurchasesOfNonMarketableEquitySecurities,
        AcquisitionsNetOfCashAcquired,
        // 投資活動によるキャッシュ・フロー (tōshi katsudō ni yoru kyasshu furō): cash flows from investing activities
        NetCashUsedInInvestingActivities,
        // 財務活動によるキャッシュ・フロー (zaimu katsudō ni yoru kyasshu furō): cash flows from financing activities
        NetCashUsedInFinancingActivities,
        ProceedsRelatedToEmployeeStockPlans,
        // 自己株式の取得による支出 (jiko kabushiki no shutoku ni yoru shishutsu): purchase of treasury shares
        PaymentsRelatedToRepurchasesOfCommonStock,
        PaymentsRelatedToEmployeeStockPlanTaxes,
        // 配当金の支払額 (haitōkin no shiharaigaku): dividends paid
        // 親会社の所有者への配当金の支払額 (oyagaisha no shoyūsha e no haitōkin no shiharaigaku): dividends paid to owners of the parent
        DividendsPaid,
        PrincipalPaymentsOnPropertyAndEquipmentAndIntangibleAssets,
        RepaymentOfDebt,
        // 現金及び現金同等物の増減額 (genkin oyobi genkin dōtōbutsu no zōgengaku): net change in cash and cash equivalents
        ChangeInCashAndCashEquivalents,

        // From December 2026 each new item is named after the us-gaap
        // element that reports it, the canon (other taxonomies map onto
        // it), and goes last, so the wire's numbers for the others hold.
        RestrictedCashCurrent,
        RestrictedCashNoncurrent,
        // Notes and loans owed to the company, due after a year (Tesla's
        // MyPower customer notes).
        LongTermAccountsNotesAndLoansReceivableNetNoncurrent = r"^MyPower customer notes receivable, net of current portion$",
        // Equity securities at fair value through income (NVIDIA's
        // marketable equity securities).
        EquitySecuritiesFvNi = r"^Marketable equity securities$",
        // Subsidiaries' equity held by others: within equity
        // (noncontrolling interests), and redeemable, between liabilities
        // and equity (Tesla's, from SolarCity's funds).
        MinorityInterest = r"^Noncontrolling interests in subsidiaries$",
        RedeemableNoncontrollingInterestEquityCarryingAmount = r"^Redeemable noncontrolling interests in subsidiaries$",
        // The parent's own temporary equity: securities redeemable for cash
        // (Tesla's convertible notes, 2013-2019; its convertible preferred
        // before its IPO).
        TemporaryEquityCarryingAmountAttributableToParent,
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
    out.push_str(");\n\n# The label regex of the item NAME, or undef.\nsub label { $LABEL{$_[0]} }\n\n1;\n");
    out
}

#[cfg(test)]
mod label_tests {
    use super::*;

    /// Each item's label is a regex Rust's regex crate takes (Perl's
    /// takes a superset), and the sources' literal labels of an item
    /// match it, ignoring case as they're matched.
    #[test]
    fn labels_compile_and_the_sources_labels_match_them() {
        let (mut checked, mut unmatched) = (0, Vec::new());
        for item in Item::ALL {
            let Some(label) = item.label() else { continue };
            let re = regex::Regex::new(&format!("(?i){label}")).unwrap_or_else(|e| panic!("{item:?}: {e}"));
            // An XBRL axis member's name ("... [Member]") is a tag, not a
            // printed label.
            for (l, _) in crate::sources::edgar::labels::LABELS.iter().filter(|(l, i)| *i == item && !l.ends_with("[Member]")) {
                if !re.is_match(l) { unmatched.push(format!("{item:?}: {l:?}")) }
                checked += 1;
            }
        }
        assert!(unmatched.is_empty(), "EDGAR's labels not their items':\n{}", unmatched.join("\n"));
        assert!(checked >= 30, "{checked}");
    }

    /// perl/Items.pm is the macro's.
    #[test]
    fn perls_copy_is_current() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/perl/Items.pm");
        assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), perl_module(),
                   "regenerate: cargo run -p equities --example items_pm > equities/perl/Items.pm");
    }
}

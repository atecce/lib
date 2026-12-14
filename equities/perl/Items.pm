package Items;
# Generated from lib's equities::item (items!): the regex each item's
# printed label matches. Regenerate rather than edit:
#     cargo run -p equities --example items_pm > equities/perl/Items.pm
use strict;
use warnings;

our %LABEL = (
    CashAndCashEquivalents => q{^Cash and cash equivalents$},
    MarketableSecurities => q{^(Marketable (debt )?securities|Short-term (investments|marketable securities))$},
    AccountsReceivableNet => q{^Accounts receivable(, net|, less allowances.*)?$},
    VendorNonTradeReceivables => q{^Vendor non-trade receivables$},
    Inventories => q{^Inventor(y|ies)(, net)?$},
    PrepaidExpensesAndOtherCurrentAssets => q{^Prepaid expenses and other( current assets)?$},
    OtherCurrentAssets => q{^Other current assets$},
    TotalCurrentAssets => q{^Total current assets$},
    OperatingLeaseVehiclesNet => q{^(Operating lease vehicles, net|Equipment on operating leases)$},
    SolarEnergySystemsNet => q{^(Solar energy systems,( leased and to be leased,)?|Energy generation and storage systems,) net$},
    PropertyAndEquipmentNet => q{^Property(, plant)? and equipment, net$},
    OperatingLeaseAssets => q{^Operating lease (right-of-use )?assets$},
    Goodwill => q{^Goodwill$},
    DigitalAssets => q{^Digital assets(, net)?$},
    IntangibleAssetsNet => q{^Intangible assets, net$},
    DeferredIncomeTaxAssets => q{^Deferred (tax assets|[Ii]ncome [Tt]ax(es| assets)(, non-current)?)$},
    OtherAssets => q{^(Other (non-current )?assets|Deposits and other assets)$},
    TotalAssets => q{^Total assets$},
    AccountsPayable => q{^Accounts payable$},
    AccruedAndOtherCurrentLiabilities => q{^Accrued (and other current liabilities|liabilities( and other( current liabilities)?)?)$},
    DeferredRevenue => q{^Deferred revenue$},
    ShortTermDebt => q{^((Convertible )?[Ss]hort-term debt|Convertible debt, short-term|Current portion of (long-term )?debt and (finance|capital) leases)$},
    CommercialPaper => q{^Commercial paper( and repurchase agreements?)?$},
    OtherCurrentLiabilities => q{^Other current liabilities$},
    TotalCurrentLiabilities => q{^Total current liabilities$},
    LongTermDebt => q{^Long-term debt$},
    DebtAndFinanceLeasesNetOfCurrentPortion => q{^(Long-term )?[Dd]ebt and (finance|capital) leases, net of current portion$},
    DeferredRevenueNetOfCurrentPortion => q{^Deferred revenue, (net of|less) current portion$},
    LongTermOperatingLeaseLiabilities => q{^Long-term operating lease liabilities$},
    OtherLongTermLiabilities => q{^(Other (long-term|non-current) liabilities|Long-term liabilities|Deferred tax and other long-term liabilities)$},
    TotalLiabilities => q{^Total liabilities$},
    StockholdersEquity => q{^Total (stock|share)holders' (equity|deficit)( \(deficit\))?$},
    LongTermAccountsNotesAndLoansReceivableNetNoncurrent => q{^MyPower customer notes receivable, net of current portion$},
    EquitySecuritiesFvNi => q{^Marketable equity securities$},
    MinorityInterest => q{^Noncontrolling interests in subsidiaries$},
    RedeemableNoncontrollingInterestEquityCarryingAmount => q{^Redeemable noncontrolling interests in subsidiaries$},
);

# The label regex of the item NAME, or undef.
sub label { $LABEL{$_[0]} }

1;

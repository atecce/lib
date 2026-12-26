# NVIDIA's accrued and other current liabilities by kind (lib's
# companies::nvda::AccruedAndOtherCurrentLiabilities), at each 10-Q's and
# 10-K's day from fiscal 2019, as filed: the kinds named changed over the
# years, so each is an Option but the four always shown.
/// Accrued and other current liabilities by kind, at a day, as filed from
/// fiscal 2019: the kinds named changed over the years, so each is an
/// Option but the four always shown.
struct  AccruedAndOtherCurrentLiabilities
define  yes
derive  Clone, Copy, Debug, PartialEq
fn      accrued_and_other_current_liabilities
from    ^(Taxes payable|Customer program accruals)$
to      ^Total accrued and other current liabilities$
has     ^Customer program accruals$
scale   auto

customer_program_accruals                ^Customer program accruals$
excess_inventory_purchase_obligations?   ^Excess inventory purchase obligations$
deferred_revenue                         ^Deferred revenue$
accrued_payroll_and_related_expenses     ^Accrued payroll and related expenses$
taxes_payable?                           ^Taxes payable$
product_warranty_and_return_provisions?  ^Product warranty and return provisions$
product_warranty?                        ^Product warranty$
warranty_accrual?                        ^Warranty accrual$
licenses_and_royalties?                  ^Licenses and royalties$
accrued_royalties?                       ^Accrued royalties$
licenses_payable?                        ^Licenses payable$
operating_leases?                        ^Operating lease(s| liabilities)$
unsettled_share_repurchases?             ^Unsettled share repurchases$
accrued_purchase_consideration?          ^Accrued purchase consideration$
professional_service_fees?               ^Professional service fees?$
coupon_interest_on_debt_obligations?     ^Coupon interest on debt obligations$
accrued_legal_settlement_costs?          ^Accrued legal settlement costs$
payables_to_brokers_for_unsettled_investment_trades?  ^Payables to brokers for unsettled investment trades$
other                                    ^Other$
total                                    ^Total accrued and other current liabilities$

# Cash, cash equivalents and marketable securities
# (crate::disclosures::CashAndMarketableSecurities), each balance sheet
# day's, from the liquidity table of each 10-Q's and 10-K's management's
# discussion, as filed. (The balance sheet starts with the same two rows
# but has no total row: not it.) From fiscal 2016: before, the table
# printed millions to a decimal ("$741.7") in filings otherwise in
# thousands, which the spec's one scale can't tell apart.
struct  crate::disclosures::CashAndMarketableSecurities
fn      liquidity
from    ^Cash and cash equivalents$
to      ^Cash, cash equivalents,? and marketable securities$
scale   auto

cash_and_cash_equivalents                ^Cash and cash equivalents$
marketable_securities                    ^Marketable securities$
total                                    ^Cash, cash equivalents,? and marketable securities$

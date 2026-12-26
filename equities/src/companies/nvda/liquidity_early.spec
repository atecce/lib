# Cash, cash equivalents and marketable securities
# (crate::disclosures::CashAndMarketableSecurities) before fiscal 2016, from
# the liquidity table of each 10-Q's and 10-K's management's discussion,
# which printed millions to a decimal ("$741.7") in filings otherwise in
# thousands: read in millions here (scale 1000000); nvda::liquidity()
# decides each filing's (a table in thousands after all scaled back) and a
# test holds every day to the balance sheet's own figures.
struct  crate::disclosures::CashAndMarketableSecurities
fn      liquidity_early
from    ^Cash and cash equivalents$
to      ^Cash, cash equivalents,? and marketable securities$
scale   1000000

cash_and_cash_equivalents                ^Cash and cash equivalents$
marketable_securities                    ^Marketable securities$
total                                    ^Cash, cash equivalents,? and marketable securities$

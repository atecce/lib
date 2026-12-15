# NVIDIA's other income and expense (lib's companies::nvda::OtherIncome),
# each filing's own quarter (a 10-K's year), from fiscal 2004, as filed:
# its interest income and expense and the rest; from fiscal 2027 the rest
# split into gains from equity securities and other, which the income
# statement no longer shows (one line, "Other income, net").
struct  OtherIncome
fn      other_income
period  p
flow    quarter
from    ^Interest income$
to      ^Other income(, net| \(expense\), net)$
has     ^Interest expense$
scale   auto

interest_income                          ^Interest income$
interest_expense                         ^Interest expense$ !negative
gains_from_equity_securities?            ^Gains from equity securities, net$
other_net?                               ^Other, net$
other?                                   ^Other$
other_income_net                         ^Other income(, net| \(expense\), net)$

# NVIDIA's other income and expense (lib's companies::nvda::OtherIncome),
# each filing's own quarter (a 10-K's year), from fiscal 2004, as filed:
# its interest income and expense and the rest; from fiscal 2027 the rest
# split into gains from equity securities and other, which the income
# statement no longer shows (one line, "Other income, net").
/// Other income and expense over a period (a 10-Q's quarter, a 10-K's
/// year), as filed from fiscal 2004: interest earned and paid (negative)
/// and the rest, which from fiscal 2027 it splits into gains from equity
/// securities and other (the income statement shows only their total).
struct  OtherIncome
define  yes
derive  Clone, Copy, Debug, PartialEq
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
/// "Other, net" (fiscal 2021-25).
other_net?                               ^Other, net$
/// "Other" (from fiscal 2027).
other?                                   ^Other$
/// Its total: "Other income (expense), net", or "Other income, net".
other_income_net                         ^Other income(, net| \(expense\), net)$

# JPMorgan Chase's cash flow statement, whole, as a schedule
# (crate::schedule): each line as filed, until a typed struct is drawn
# from it. Its income statement and balance sheet are typed
# (income_statement.spec, balance_sheet.spec: companies::jpm::statements).

schedule  cash flow statement
from      ^Operating activities$
to        ^Cash and due from banks and deposits with banks at the end of the period$
has       ^Net income$
period    ytd

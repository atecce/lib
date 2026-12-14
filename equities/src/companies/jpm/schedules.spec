# JPMorgan Chase's three statements, whole, as schedules (crate::schedule):
# each line as filed, until typed structs are drawn from them; and its
# notes' schedules.

schedule  income statement
from      ^Investment banking fees$
to        ^Net income$
has       ^Interest income$
has       ^Provision for credit losses$
has       ^Income before income tax expense$
period    quarter

schedule  balance sheet
from      ^Cash and due from banks$
to        ^Total liabilities and stockholders' equity$
has       ^Deposits with banks$
has       ^Total stockholders' equity$

schedule  cash flow statement
from      ^Operating activities$
to        ^Cash and due from banks and deposits with banks at the end of the period$
has       ^Net income$
period    ytd

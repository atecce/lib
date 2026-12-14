# Berkshire Hathaway's three statements, whole, as schedules
# (crate::schedule): each line as filed (its insurance and other
# businesses, and its railroad, utilities and energy, apart), until typed
# structs are drawn from them.

schedule  income statement
from      ^Revenues:?$
to        ^Net earnings attributable to Berkshire( Hathaway)? shareholders$
has       ^Insurance premiums earned$
period    quarter

schedule  assets
from      ^Insurance and Other:?$
to        ^Total assets$
has       ^Railroad, Utilities and Energy:?$

schedule  liabilities and equity
from      ^Liabilities:?$
to        ^Total liabilities and shareholders' equity$

schedule  cash flow statement
from      ^Cash flows from operating activities:?$
to        ^Cash and cash equivalents and restricted cash at (the )?end of .*$
period    ytd

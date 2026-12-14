# Tesla's three statements, whole, as schedules (crate::schedule): every
# line as filed, from its first 10-Q (2010) until the typed structs, drawn
# from today's, read them (from the end of 2017): before, their layouts
# (convertible notes outside equity, no energy business, development
# services) don't fit those structs.

schedule  balance sheet
until     2017-09-30
from      ^Cash and cash equivalents$
to        ^Total liabilities.*equity.*$
has       ^Total assets$

schedule  income statement
until     2017-09-30
from      ^Revenues?:?$
to        ^Net (loss|income|income \(loss\)|\(loss\) income)(\s+attributable\s+to\s+common\s+stockholders)?\s*$
has       ^Research and development\b
period    quarter

schedule  cash flow statement
until     2017-09-30
from      ^Cash [Ff]lows [Ff]rom [Oo]perating [Aa]ctivities:?$
to        ^Cash and cash equivalents( and restricted cash)?,? (at )?end of (the )?(period|year)$
period    ytd

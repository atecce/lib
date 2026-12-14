# Tesla's three statements, whole, as schedules (crate::schedule): every
# line as filed, back to its first 10-Q (2010), whose layouts (convertible
# notes outside equity, no energy business, development services) the
# typed structs, drawn from today's, don't fit.

schedule  balance sheet
from      ^Cash and cash equivalents$
to        ^Total liabilities.*equity.*$
has       ^Total assets$

schedule  income statement
from      ^Revenues?:?$
to        ^Net (loss|income|income \(loss\)|\(loss\) income)(\s+attributable\s+to\s+common\s+stockholders)?\s*$
has       ^Research and development\b
period    quarter

schedule  cash flow statement
from      ^Cash [Ff]lows [Ff]rom [Oo]perating [Aa]ctivities:?$
to        ^Cash and cash equivalents( and restricted cash)?,? (at )?end of (the )?(period|year)$
period    ytd

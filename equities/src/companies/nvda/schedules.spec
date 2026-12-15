# NVIDIA's schedules beside its three statements (crate::schedule): each a
# note's table, its lines as filed, read by perl/literals.pl.

schedule  accrued and other current liabilities
from      ^Customer program accruals$
to        ^Total accrued and other current liabilities$

schedule  other long-term liabilities
from      ^Income tax payable$
to        ^Total other long-term liabilities$

schedule  deferred revenue
from      ^Balance at beginning of period$
to        ^Balance at end of period$
has       ^Deferred revenue additions$
period    ytd

schedule  other income
from      ^Interest income$
to        ^Other income(, net| \(expense\), net)$
has       ^Interest expense$
period    quarter

schedule  notes
from      ^\d.*Notes Due \d{4}$
to        ^Net carrying amount$
column    3

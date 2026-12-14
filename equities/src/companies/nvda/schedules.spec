# NVIDIA's schedules beside its three statements (crate::schedule): each a
# note's table, its lines as filed, read by perl/literals.pl.

schedule  inventories
from      ^Raw materials$
to        ^Total( inventories)?$
has       ^Work[ -]in[ -]process$

schedule  accrued and other current liabilities
from      ^Customer program accruals$
to        ^Total accrued and other current liabilities$

schedule  other long-term liabilities
from      ^Income tax payable$
to        ^Total other long-term liabilities$

schedule  product warranty
from      ^Balance at beginning of period$
to        ^Balance at end of period$
has       ^(Additions|Utilization)$
period    quarter

schedule  deferred revenue
from      ^Balance at beginning of period$
to        ^Balance at end of period$
has       ^Deferred revenue additions$
period    ytd

schedule  revenue by market platform
from      ^(Data Center|Datacenter|Compute|Gaming)$
to        ^Total revenue$
has       ^(Gaming|Edge Computing|Hyperscale)$
has       ^(Data Center|Datacenter|Compute|Hyperscale)$
period    quarter

schedule  revenue by region
from      ^United States$
to        ^Total revenue$
period    quarter

schedule  revenue by segment
from      ^Compute & Networking$
to        ^Total$
has       ^Graphics$
period    quarter

schedule  other income
from      ^Interest income$
to        ^Other income(, net| \(expense\), net)$
has       ^Interest expense$
period    quarter

schedule  notes
from      ^\d.*Notes Due \d{4}$
to        ^Net carrying amount$
column    3

schedule  stock-based compensation
from      ^Cost of revenue$
to        ^Total$
has       ^Sales, general and administrative$
period    quarter

# Apple's future payments under unconditional purchase obligations
# (crate::disclosures::MaturityLadder), each 10-K's and 10-Q's, from its
# commitments note: each fiscal year's ("2026 (remaining nine months)" in a
# 10-Q), "Thereafter", and the total. The table has no title: it's printed
# just after the share-based compensation table (from fiscal 2020) or just
# after the operating leases' ladder (before ASC 842), a ladder with a
# "Thereafter" row; so "follows" one of those. A ladder under a
# date ("June 29, 2013": its term debt's, in 2013's 10-Qs) isn't it.
struct  crate::disclosures::MaturityLadder
fn      purchase_obligations
from    ^(fiscal )?\d{4}( \([^)]*\))?$
to      ^Total$
has     (?i:thereafter)$
follows ^(Income tax benefit related to share-based compensation( expense)?|Thereafter)\t
noheader ^\w+ \d{1,2}, \d{4}$
yearrows yes
scale   auto

years*              ^(fiscal )?\d{4}( \([^)]*\))?$ || ^Thereafter$
total               ^Total$
imputed_interest?   ^Less imputed interest$
present_value?      ^Present value of net future minimum lease payments$

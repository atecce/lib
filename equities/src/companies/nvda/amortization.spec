# NVIDIA's amortization to come of its intangible assets
# (crate::disclosures::MaturityLadder), at each 10-Q's and 10-K's day, from
# its intangibles note: each fiscal year's expense ("Remainder of 2027",
# "2028", ..., "2032 and thereafter") and their total. A table is it only
# under a heading with amortization's word (its leases' table runs the
# same years).
struct  crate::disclosures::MaturityLadder
fn      amortization
from    ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$
to      ^Total$
end     first
has     ^\d{4}$
has     (?i:thereafter)$
header  (?i:amortization)
yearrows yes
scale   auto

years*              ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$ || ^Thereafter$
total               ^Total$
imputed_interest?   ^Less imputed interest$
present_value?      ^Present value of net future minimum lease payments$

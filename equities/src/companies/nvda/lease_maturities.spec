# NVIDIA's operating lease payments due (crate::disclosures::MaturityLadder),
# at each 10-Q's and 10-K's day, from its leases note: each fiscal year's
# payments ("Remainder of 2027", "2028", ..., "2032 and thereafter") and
# their total; since fiscal 2020 (ASC 842) the imputed interest in them and
# their present value, the liability, too. Before, the 10-Ks' "Future
# Minimum Lease Obligations" end at the total. A table is it only under a
# heading with a lease's words.
struct  crate::disclosures::MaturityLadder
fn      lease_maturities
from    ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$
to      ^(Total|Present value of net future minimum lease payments)$
has     ^\d{4}$
has     (?i:thereafter)$
header  (?i:lease)
yearrows yes
scale   auto

years*              ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$ || ^Thereafter$
total               ^Total$
imputed_interest?   ^Less imputed interest$
present_value?      ^Present value of net future minimum lease payments$

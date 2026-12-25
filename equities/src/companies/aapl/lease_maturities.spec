# Apple's lease payments due (crate::disclosures::MaturityLadder), each
# 10-K's, from its leases note: each fiscal year's undiscounted payments,
# operating and finance together (the table's Total column), "Thereafter",
# their total, the imputed interest (in parentheses) and the lease
# liabilities they come to. The table's own last row names it.
struct  crate::disclosures::MaturityLadder
fn      lease_maturities
from    ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$
to      ^Total lease liabilities$
has     ^\d{4}$
has     (?i:thereafter)$
column  3
yearrows yes
scale   auto

years*              ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$ || ^Thereafter$
total               ^Total undiscounted liabilities$
imputed_interest?   ^Less: Imputed interest$
present_value?      ^Total lease liabilities$

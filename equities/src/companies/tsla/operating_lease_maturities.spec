# Tesla's operating lease payments due (crate::disclosures::MaturityLadder),
# each 10-K's, from its leases note: the operating leases' column (the table
# prints operating then finance): each year's payments, "Thereafter",
# their total, the interest in them and their present value, the
# obligation. A table is it only under its columns' heading.
struct  crate::disclosures::MaturityLadder
fn      operating_lease_maturities
from    ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$
to      ^Present value of lease obligations$
has     ^\d{4}$
has     (?i:thereafter)$
header  (?i:operating)
column  1
yearrows yes
scale   auto

years*              ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$ || ^Thereafter$
total               ^Total minimum lease payments$
imputed_interest?   ^Less: Interest$
present_value?      ^Present value of lease obligations$

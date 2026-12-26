# Apple's term debt principal due (crate::disclosures::MaturityLadder),
# each 10-K's, from its debt note: each fiscal year's principal,
# "Thereafter", and the total principal. The table's last row names it.
struct  crate::disclosures::MaturityLadder
fn      debt_maturities
from    ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$
to      ^Total term debt( principal)?$
has     ^\d{4}$
has     (?i:thereafter)$
yearrows yes
scale   auto

years*              ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$ || ^Thereafter$
total               ^Total term debt( principal)?$
imputed_interest?   ^Less imputed interest$
present_value?      ^Present value of net future minimum lease payments$

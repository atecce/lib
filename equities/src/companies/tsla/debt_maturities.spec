# Tesla's debt principal due (crate::disclosures::MaturityLadder), each
# 10-K's, from its debt note: each year's, recourse and non-recourse
# together (the table's Total column), "Thereafter", and the total. A table
# is it only under its columns' heading ("Recourse debt ... Total").
struct  crate::disclosures::MaturityLadder
fn      debt_maturities
from    ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$
to      ^Total$
end     first
has     ^\d{4}$
has     (?i:thereafter)$
header  (?i:recourse)
column  3
yearrows yes
scale   auto

years*              ^(Remainder of |\w+ months end(ing|ed) \w+ \d{1,2}, )?(fiscal )?\d{4}( and thereafter| \([^)]*\))?$ || ^Thereafter$
total               ^Total$
imputed_interest?   ^Less imputed interest$
present_value?      ^Present value of net future minimum lease payments$

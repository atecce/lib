# Apple's amortizable intangible assets' future amortization
# (crate::disclosures::MaturityLadder): each fiscal year's expense
# ("2026 (remaining nine months)" in a 10-Q), "Thereafter", and the total
# (the net amortizable intangibles). The table has no title: it's the one
# printed just after the intangible assets table ("follows").
struct  crate::disclosures::MaturityLadder
fn      intangible_amortization
from    ^(fiscal )?\d{4}( \([^)]*\))?$
to      ^Total$
has     (?i:thereafter)$
follows intangible assets\t
yearrows yes
scale   auto

years*              ^(fiscal )?\d{4}( \([^)]*\))?$ || ^Thereafter$
total               ^Total$
imputed_interest?   ^Less imputed interest$
present_value?      ^Present value of net future minimum lease payments$

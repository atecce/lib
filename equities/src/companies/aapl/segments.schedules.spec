# Apple's net sales by region (its segments, with their operating income)
# and by product: each filing's own quarter (a 10-K's year), every line as
# filed (a footnote mark, "Greater China (a)", in the label). It files no
# cross of the two.

schedule  net sales by segment
from      ^Americas$
to        ^Total net sales$
end       first
has       ^Greater China( \([a-z]\))?$
period    quarter

schedule  segment results
from      ^Americas:$
to        ^Operating income$
has       ^Greater China:$
headings  yes
period    quarter

schedule  net sales by category
from      ^iPhone.*$
to        ^Total net sales$
end       first
has       ^(Services|iTunes, [Ss]oftware and [Ss]ervices)( \([a-z]\))?$
period    quarter

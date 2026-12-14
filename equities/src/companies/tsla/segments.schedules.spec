# Tesla's revenues by product and by region, and its segments: each
# filing's own quarter (a 10-K's year), every line as filed. It files no
# cross of the two.

schedule  revenues by source
from      ^Automotive sales( with(out)? resale value guarantee)?$
to        ^Total revenues$
has       ^Total revenues from sales and services$
period    quarter

schedule  segments
from      ^Automotive( & services and other)? segment$
to        ^Gross profit$
has       ^Energy generation and storage segment$
headings  yes
period    quarter

schedule  revenues by region
from      ^United States$
to        ^Total$
has       ^China$
period    quarter

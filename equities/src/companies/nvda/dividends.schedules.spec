# Cash dividends declared per share, each filing's own: a 10-Q's quarter,
# a 10-K's year (its fourth quarter is the year less the three before),
# as filed (per share as the shares were then), unscaled. With the splits,
# what un-adjusts the compiled closes (crate::prices::actual).
schedule  dividends per share
from      ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
to        ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
period    quarter
scale     1

# From 2019 the amount is only in the equity statement's label; a 10-Q's
# first such row is its quarter's.
schedule  dividends per share in label
from      ^Cash dividends declared and paid \(\$\s*[\d.]+ per common share\)$
to        ^Cash dividends declared and paid \(\$\s*[\d.]+ per common share\)$
capture   \(\$\s*([\d.]+) per common share\)
period    quarter
scale     1

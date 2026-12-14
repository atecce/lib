# Cash dividends declared per share, each filing's own: a 10-Q's quarter,
# a 10-K's year (its fourth quarter is the year less the three before),
# as filed (per share as the shares were then), unscaled. With the splits,
# what un-adjusts the compiled closes (crate::prices::actual).
schedule  dividends per share
from      ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
to        ^(Cash dividends declared( and paid)? per (common )?share|Dividends and dividend equivalents declared per share or RSU)$
period    quarter
scale     1

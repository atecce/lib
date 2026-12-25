# NVIDIA's restricted stock units (with its performance and market-based
# ones) over each period (crate::disclosures::AwardRollForward), from the
# note's roll forward: shares in the filing's unit, the weighted-average
# grant-date fair value a share (dollars). A 10-K's year; a 10-Q's year to
# date. From fiscal 2016 (generated.txt's day): the units' table alone, or
# beside the options' with the units first, so their figures are a row's
# first two. Before, awards_combined.spec. nvda::rsus() joins them.
struct  crate::disclosures::AwardRollForward
fn      awards
period  period
flow    ytd
from    ^Balances?(,| as of| at)
to      ^Balances?(,| as of| at)
has     ^Granted$
has     ^Vested
scale   auto

beginning              ^Balances?(,| as of| at)@-2 !column 1
granted                ^Granted$@-1 !column 1
vested                 ^Vested( [Rr]estricted [Ss]tock)?$@-1 !column 1
forfeited              ^(Canceled and forfeited|Forfeited|Canceled|Cancelled)$@-1 !column 1
ending                 ^Balances?(,| as of| at)@-1 !column 1
beginning_fair_value   ^Balances?(,| as of| at)@-2 !column 2 !scale 1
granted_fair_value     ^Granted$@-1 !column 2 !scale 1
vested_fair_value      ^Vested( [Rr]estricted [Ss]tock)?$@-1 !column 2 !scale 1
forfeited_fair_value   ^(Canceled and forfeited|Forfeited|Canceled|Cancelled)$@-1 !column 2 !scale 1
ending_fair_value      ^Balances?(,| as of| at)@-1 !column 2 !scale 1

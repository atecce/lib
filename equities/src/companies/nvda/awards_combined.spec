# NVIDIA's restricted stock units before fiscal 2016
# (crate::disclosures::AwardRollForward): one table rolls options and units
# forward side by side, the units' two columns last, so each figure is
# read from the end of its row. Its fiscal 2011–2014 tables count whole
# shares in filings otherwise in thousands: nvda::rsus() corrects them.
struct  crate::disclosures::AwardRollForward
fn      awards_combined
period  period
flow    ytd
from    ^Balances?(,| as of| at)
to      ^Balances?(,| as of| at)
has     ^Granted$
has     ^Vested
scale   auto

beginning              ^Balances?(,| as of| at)@-2 !column -2
granted                ^Granted$@-1 !column -2
vested                 ^Vested( [Rr]estricted [Ss]tock)?$@-1 !column -2
forfeited              ^(Canceled and forfeited|Forfeited|Canceled|Cancelled)$@-1 !column -2
ending                 ^Balances?(,| as of| at)@-1 !column -2
beginning_fair_value   ^Balances?(,| as of| at)@-2 !column -1 !scale 1
granted_fair_value     ^Granted$@-1 !column -1 !scale 1
vested_fair_value      ^Vested( [Rr]estricted [Ss]tock)?$@-1 !column -1 !scale 1
forfeited_fair_value   ^(Canceled and forfeited|Forfeited|Canceled|Cancelled)$@-1 !column -1 !scale 1
ending_fair_value      ^Balances?(,| as of| at)@-1 !column -1 !scale 1

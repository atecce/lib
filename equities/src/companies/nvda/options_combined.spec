# NVIDIA's stock options rolled forward (crate::disclosures::OptionRollForward),
# from fiscal 2016's 10-K to fiscal 2018's, where one table carries the
# restricted stock units (its first two columns) and the options (the third
# and fourth: shares, weighted-average exercise price), in millions: the
# options' start, exercised and cancelled, and end (none granted).
struct  crate::disclosures::OptionRollForward
fn      options_combined
period  period
flow    ytd
from    ^Balances?,
to      ^Balances?,
has     ^Exercised$
has     ^Vested restricted stock$
scale   auto

beginning          ^Balances?,@1 !column 3
granted            ^Granted$@-1 !column 3
exercised          ^Exercised$@-1 !column 3
cancelled          ^(Cancell?ed|Canceled and forfeited|Forfeited)$@-1 !column 3
ending             ^Balances?,@-1 !column 3
beginning_price    ^Balances?,@1 !column 4 !scale 1
granted_price      ^Granted$@-1 !column 4 !scale 1
exercised_price    ^Exercised$@-1 !column 4 !scale 1
cancelled_price    ^(Cancell?ed|Canceled and forfeited|Forfeited)$@-1 !column 4 !scale 1
ending_price       ^Balances?,@-1 !column 4 !scale 1

# NVIDIA's stock options rolled forward (crate::disclosures::OptionRollForward),
# a 10-K's (to fiscal 2014): its last year's options outstanding at the
# start, granted, exercised and cancelled, and outstanding at the end, in
# whole shares (the table counts shares in a filing otherwise in
# thousands: scale 1); each with its weighted-average exercise price. The
# first column is the awards available for grant, the second the options
# (restricted stock units follow in the later tables, unread here).
struct  crate::disclosures::OptionRollForward
fn      options_annual
period  period
flow    ytd
from    ^Balances?,
to      ^Balances?,
has     ^Granted$
has     ^Exercised$
header  [Aa]vailable
scale   1

beginning          ^Balances?,@-2 !column 2
granted            ^Granted$@-1 !column 2
exercised          ^Exercised$@-1 !column 2
cancelled          ^(Cancell?ed|Canceled and forfeited|Forfeited)$@-1 !column 2
ending             ^Balances?,@-1 !column 2
beginning_price    ^Balances?,@-2 !column 3
granted_price      ^Granted$@-1 !column 3
exercised_price    ^Exercised$@-1 !column 3
cancelled_price    ^(Cancell?ed|Canceled and forfeited|Forfeited)$@-1 !column 3
ending_price       ^Balances?,@-1 !column 3

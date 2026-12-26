# NVIDIA's stock options rolled forward (crate::disclosures::OptionRollForward),
# a 10-Q's (fiscal 2007-2018): options outstanding at the year's start,
# granted, exercised and cancelled in the year to date, and outstanding at
# its end, at the filing's scale (thousands, millions from fiscal 2016;
# whole shares before fiscal 2010, which nvda::options() scales back);
# each with its weighted-average exercise price. The
# table has no "available for grant" column (a 10-K's has: options_annual).
struct  crate::disclosures::OptionRollForward
fn      options_quarterly
period  period
flow    ytd
from    ^Balances?,
to      ^Balances?,
has     ^Granted$
has     ^Exercised$
noheader [Aa]vailable
scale   auto

beginning          ^Balances?,@1 !column 1
granted            ^Granted$@-1 !column 1
exercised          ^Exercised$@-1 !column 1
cancelled          ^(Cancell?ed|Canceled and forfeited|Forfeited)$@-1 !column 1
ending             ^Balances?,@-1 !column 1
beginning_price    ^Balances?,@1 !column 2 !scale 1
granted_price      ^Granted$@-1 !column 2 !scale 1
exercised_price    ^Exercised$@-1 !column 2 !scale 1
cancelled_price    ^(Cancell?ed|Canceled and forfeited|Forfeited)$@-1 !column 2 !scale 1
ending_price       ^Balances?,@-1 !column 2 !scale 1

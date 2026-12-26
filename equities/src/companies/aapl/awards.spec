# Apple's restricted stock units over each period (crate::disclosures::
# AwardRollForward), from the note's roll forward: units in thousands (the
# first column), the weighted-average grant-date fair value a unit (the
# second, in dollars). A 10-K's year; a 10-Q's year to date. To fiscal
# 2016 a 10-K's table rolls three years forward: its last year is read
# (the second-to-last balance its start, the last rows its changes).
struct  crate::disclosures::AwardRollForward
fn      awards
period  period
flow    ytd
from    ^Balance a[st]
to      ^Balance a[st]
has     ^RSUs granted$
scale   1000

beginning              ^Balance a[st]@-2 !column 1
granted                ^RSUs granted$@-1 !column 1
vested                 ^RSUs vested$@-1 !column 1
forfeited              ^RSUs (forfeited|cancell?ed)$@-1 !column 1
ending                 ^Balance a[st]@-1 !column 1
beginning_fair_value   ^Balance a[st]@-2 !column 2 !scale 1
granted_fair_value     ^RSUs granted$@-1 !column 2 !scale 1
vested_fair_value      ^RSUs vested$@-1 !column 2 !scale 1
forfeited_fair_value   ^RSUs (forfeited|cancell?ed)$@-1 !column 2 !scale 1
ending_fair_value      ^Balance a[st]@-1 !column 2 !scale 1

# Tesla's vehicle production by model, from its quarterly update letters'
# operational summaries (8-Ks): Q1 2019's, which its release gave in
# prose, Q2 2019's again. No total: its models' sum.
struct  VehiclesByModel
fn      production_in_letters
form    8-K
period  p
const   measure: crate::breakdown::Measure::Production
const   model_s: None
const   model_x: None
const   approximate: false
from    ^Model S/X production$
to      ^Model 3 production$
scale   1

model_3_y?                               ^Model 3 production$
model_s_x?                               ^Model S/X production$
other_models?                            ^Other Models production$
total?                                   ^Total production$

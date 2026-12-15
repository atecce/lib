# Tesla's vehicle production by model, each quarter (lib's
# companies::tsla::VehiclesByModel, a crate::breakdown::Breakdown of
# units along product), from its quarterly production and deliveries
# releases (8-Ks, from Q2 2019): Model S/X and Model 3 (Model 3/Y from
# 2020) to 2023; Model 3/Y and Other Models (S, X and Cybertruck) since.
# Its Q1 2019 is the update letter's (production.letter.spec).
struct  VehiclesByModel
fn      production
form    8-K
period  p
const   measure: crate::breakdown::Measure::Production
const   model_s: None
const   model_x: None
const   approximate: false
from    ^Model (S/X|3)
to      ^Total$
end     first
column  1
scale   1

model_3_y?                               ^Model 3((/|&#47;)Y)?$
model_s_x?                               ^Model S/X$
other_models?                            ^Other Models$
total?                                   ^Total$

# Berkshire's equity securities by industry at a quarter's end, at their
# fair value, as its investments note tables them (lib's
# companies::brk::EquitySecurities): banks, insurance and finance;
# consumer products; commercial, industrial and other. The note's total
# has no label: their sum.
struct  EquitySecurities
fn      equity_securities_at_fair_value
const   basis: super::Basis::FairValue
from    ^Banks, insurance and finance$
to      ^Commercial, industrial and other$
end     first
column  -1
scale   auto

banks_insurance_and_finance              ^Banks, insurance and finance$
consumer_products                        ^Consumer products$
commercial_industrial_and_other          ^Commercial, industrial and other$

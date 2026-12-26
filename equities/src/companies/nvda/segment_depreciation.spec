# NVIDIA's segment results with depreciation (companies::nvda::
# SegmentDepreciation), its segment note's table to fiscal 2020: the
# filing's own period's block (a 10-Q's quarter, a 10-K's year), the GPU
# segment's column (the first) and the whole's (the last).
struct  SegmentDepreciation
fn      segment_depreciation
period  p
flow    quarter
from    ^Revenue$
to      ^Operating income \(loss\)$
has     ^Depreciation and amortization expenses?$
end     first
scale   auto

gpu_revenue                ^Revenue$@1 !column 1
gpu_depreciation           ^Depreciation and amortization expenses?$@1 !column 1
gpu_operating_income       ^Operating income \(loss\)$@1 !column 1
revenue                    ^Revenue$@1 !column -1
depreciation               ^Depreciation and amortization expenses?$@1 !column -1
operating_income           ^Operating income \(loss\)$@1 !column -1

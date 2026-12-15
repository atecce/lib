# NVIDIA's dividends per share from 2019, where the amount is only in the
# equity statement's label ("Cash dividends declared and paid ($0.04 per
# common share)"): a 10-Q's first such row is its quarter's. Into
# crate::disclosures::DividendsPerShare, as dividends.spec's.
struct  crate::disclosures::DividendsPerShare
fn      dividends_per_share_in_label
period  period
flow    quarter
from    ^Cash dividends declared and paid \(\$\s*[\d.]+ per common share\)$
to      ^Cash dividends declared and paid \(\$\s*[\d.]+ per common share\)$
scale   1

per_share                                ^Cash dividends declared and paid \(\$\s*[\d.]+ per common share\)$@1 ~ \(\$\s*([\d.]+) per common share\)

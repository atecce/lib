# Apple's segments' results (lib's companies::aapl::SegmentResults, a
# crate::breakdown::Breakdown along geography): each region's net sales
# and operating income, each filing's own quarter (a 10-K's year), to
# 2025's third quarter. The table heads each region's lines with its name
# ("Americas:"), so they are read headed: "Americas: Operating income". It
# prints no totals. From its 2025 10-K, segment_results_columns.spec.
struct  SegmentResults
fn      segment_results_down
period  p
flow    quarter
from    ^Americas:$
to      ^Operating income$
has     ^Greater China:$
headings yes
scale   auto

americas_net_sales                       ^Americas: Net sales$
americas_operating_income                ^Americas: Operating income(/\(loss\))?$
europe_net_sales                         ^Europe: Net sales$
europe_operating_income                  ^Europe: Operating income(/\(loss\))?$
greater_china_net_sales                  ^Greater ?China: Net sales$
greater_china_operating_income           ^Greater ?China: Operating income(/\(loss\))?$
japan_net_sales                          ^Japan: Net sales$
japan_operating_income                   ^Japan: Operating income(/\(loss\))?$
rest_of_asia_pacific_net_sales           ^Rest of ?Asia Pacific: Net sales$
rest_of_asia_pacific_operating_income    ^Rest of ?Asia Pacific: Operating income(/\(loss\))?$
retail_net_sales?                        ^Retail: Net sales$
retail_operating_income?                 ^Retail: Operating income$
corporate_operating_income?              ^Corporate: Operating income(/\(loss\))?$
total_net_sales?                         ^Total: Net sales$
total_operating_income?                  ^Total: Operating income(/\(loss\))?$

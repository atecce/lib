# Apple's segments' results from its 2025 10-K on (lib's
# companies::aapl::SegmentResults), the regions across and the measures
# down ("Americas" ... "Corporate", "Total"; "Net sales", "Cost of sales",
# ..., "Operating income/(loss)"), the corporate costs no region bears in
# a column of their own: read across, "Americas: Net sales", into the
# fields segment_results.spec reads from the table printed down.
struct  SegmentResults
fn      segment_results_across
period  p
flow    quarter
from    ^Americas$
to      ^Operating income(/\(loss\))?$
has     ^Cost of sales$
end     first
columns yes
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

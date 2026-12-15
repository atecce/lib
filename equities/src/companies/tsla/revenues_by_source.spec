# Tesla's revenues by source (lib's companies::tsla::RevenuesBySource, a
# crate::breakdown::Breakdown along products): each filing's own quarter
# (a 10-K's year), from 2018, each line as filed. Automotive sales were
# filed with and without a resale value guarantee to 2022, as one since.
struct  RevenuesBySource
fn      revenues_by_source
period  p
flow    quarter
from    ^Automotive sales( with(out)? resale value guarantee)?$
to      ^Total revenues$
has     ^Total revenues from sales and services$
scale   auto

automotive_sales?                                  ^Automotive sales$
automotive_sales_without_resale_value_guarantee?   ^Automotive sales without resale value guarantee$
automotive_sales_with_resale_value_guarantee?      ^Automotive sales with resale value guarantee$
automotive_regulatory_credits                      ^Automotive regulatory credits$
energy_generation_and_storage_sales                ^Energy generation and storage sales$
services_and_other                                 ^Services and other$
total_revenues_from_sales_and_services             ^Total revenues from sales and services$
automotive_leasing                                 ^Automotive leasing$
energy_generation_and_storage_leasing              ^Energy generation and storage leasing$
total_revenues                                     ^Total revenues$

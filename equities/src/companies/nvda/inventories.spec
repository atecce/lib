# Inventories by stage (crate::disclosures::Inventories), from each
# 10-Q's and 10-K's inventories disclosure, as filed.
struct  crate::disclosures::Inventories
fn      inventories
from    ^Raw materials$
to      ^Total( inventories)?$
has     ^Work[ -]in[ -]process$
scale   auto

raw_materials                            ^Raw materials$
work_in_process                          ^Work[ -]in[ -]process$
finished_goods                           ^Finished goods.*$
service_parts?                           ^Service parts$
total                                    ^Total( inventories)?$

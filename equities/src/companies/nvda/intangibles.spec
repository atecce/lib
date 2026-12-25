# NVIDIA's intangible assets (crate::disclosures::Intangibles), at each
# 10-Q's and 10-K's day, from its intangibles note: each class's gross
# carrying amount, accumulated amortization and net carrying amount, the
# row's first three cells (the period's; the last year end's follow).
struct  crate::disclosures::Intangibles
fn      intangibles
from    ^Acquisition-related intangible assets$
to      ^Total intangible assets$
has     ^Patents and licensed technology$
scale   auto

acquisition_related_gross                       ^Acquisition-related intangible assets$ !column 1
acquisition_related_amortization                ^Acquisition-related intangible assets$ !column 2
acquisition_related_net                         ^Acquisition-related intangible assets$ !column 3
patents_and_licensed_technology_gross           ^Patents and licensed technology$ !column 1
patents_and_licensed_technology_amortization    ^Patents and licensed technology$ !column 2
patents_and_licensed_technology_net             ^Patents and licensed technology$ !column 3
gross                                           ^Total intangible assets$ !column 1
amortization                                    ^Total intangible assets$ !column 2
net                                             ^Total intangible assets$ !column 3

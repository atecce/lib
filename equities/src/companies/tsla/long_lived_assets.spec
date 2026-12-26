# Tesla's long-lived assets by region (lib's
# companies::tsla::LongLivedAssetsByRegion), each balance sheet day's, from
# its segment note's geography table, as filed. Its revenues by region
# start "United States" too but are headed by their periods ("Three Months
# Ended"): not it.
struct  LongLivedAssetsByRegion
fn      long_lived_assets
from    ^United States$
to      ^Total$
noheader (Months|Year|Years) Ended
scale   auto

united_states                            ^United States$
international?                           ^International$
germany?                                 ^Germany$
china?                                   ^China$
other_international?                     ^Other [Ii]nternational$
total                                    ^Total$

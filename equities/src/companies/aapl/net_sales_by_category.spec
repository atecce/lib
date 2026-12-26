# Apple's net sales by category (lib's companies::aapl::NetSalesByCategory,
# a crate::breakdown::Breakdown along products): each filing's own quarter
# (a 10-K's year), each line as filed, a footnote mark allowed. The lines
# of some years only are Options: iPod, iTunes, Accessories to 2014; Other
# Products to 2018; Wearables, Home and Accessories, and Services, since.
struct  NetSalesByCategory
fn      net_sales_by_category
period  p
flow    quarter
from    ^iPhone.*$
to      ^Total net sales$
end     first
has     ^(Services|iTunes, [Ss]oftware and [Ss]ervices)( \([a-z0-9]{1,2}\))?$
scale   auto

iphone                                   ^iPhone(&#174;|Â®)?( \([a-z0-9]{1,2}\))?$
mac                                      ^Mac(&#174;|Â®)?( \([a-z0-9]{1,2}\))?$
ipad                                     ^iPad(&#174;|Â®)?( \([a-z0-9]{1,2}\))?$
wearables_home_and_accessories?          ^Wearables, Home and Accessories( \([a-z0-9]{1,2}\))?$
services?                                ^Services( \([a-z0-9]{1,2}\))?$
other_products?                          ^Other [Pp]roducts( \([a-z0-9]{1,2}\))?$
ipod?                                    ^iPod( \([a-z0-9]{1,2}\))?$
itunes_software_and_services?            ^iTunes, [Ss]oftware and [Ss]ervices( \([a-z0-9]{1,2}\))?$
accessories?                             ^Accessories( \([a-z0-9]{1,2}\))?$
total_net_sales                          ^Total net sales$

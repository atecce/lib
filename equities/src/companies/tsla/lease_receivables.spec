# Tesla's net investment in sales-type leases (companies::tsla::
# LeaseReceivables), its leases note, each balance sheet day: gross lease
# receivables, unearned interest income, the allowance for expected credit
# losses (where shown), the net, and where it's reported.
struct  LeaseReceivables
fn      lease_receivables
from    ^Gross lease receivables$
to      ^Other non-current assets$
has     ^Unearned interest income$
has     ^Net investment in sales-type leases$
scale   auto

gross                ^Gross lease receivables$
unearned_interest    ^Unearned interest income$
allowance?           ^Allowance for expected credit losses$
net                  ^Net investment in sales-type leases$@1
current              ^Prepaid expenses and other current assets$
non_current          ^Other non-current assets$

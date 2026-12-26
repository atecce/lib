# Apple's provision for income taxes by jurisdiction and kind
# (crate::disclosures::TaxProvision), each 10-K's year, from its income
# tax note: under "Federal:", "State:" ("State and local:" later) and
# "Foreign:", each current and deferred, then the provision.
struct  crate::disclosures::TaxProvision
fn      tax_provision
period  period
from    ^Federal:?$
to      ^Provision for income taxes$
headings yes
scale   auto

federal_current     ^Federal: Current$
federal_deferred    ^Federal: Deferred$
state_current       ^State( and local)?: Current$
state_deferred      ^State( and local)?: Deferred$
foreign_current     ^Foreign: Current$
foreign_deferred    ^Foreign: Deferred$
other               ^Other income taxes$
total               (^|: )Provision for income taxes$

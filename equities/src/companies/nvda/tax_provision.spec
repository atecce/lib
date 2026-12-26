# NVIDIA's income tax expense by kind and jurisdiction
# (crate::disclosures::TaxProvision), each 10-K's year, from its income
# tax note: under "Current income taxes:" and "Deferred taxes:", federal,
# state and foreign; any charge in lieu of taxes for its stock option
# plans (to fiscal 2017); then the expense (or benefit).
struct  crate::disclosures::TaxProvision
fn      tax_provision
period  period
from    ^Current( income taxes)?:?$
to      ^Income tax expense( \(benefit\))?$
headings yes
scale   auto

federal_current     ^Current( income taxes)?: Federal$
state_current       ^Current( income taxes)?: State$
foreign_current     ^Current( income taxes)?: Foreign$
federal_deferred    ^Deferred( taxes| income taxes)?: Federal$
state_deferred      ^Deferred( taxes| income taxes)?: State$
foreign_deferred    ^Deferred( taxes| income taxes)?: Foreign$
other               Charge in lieu of taxes
total               (^|: )Income tax expense( \(benefit\))?$

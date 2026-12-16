# Berkshire's net earnings attributable to its shareholders by business,
# after tax, as its management's discussion tables them (lib's
# companies::brk::EarningsByBusiness): insurance underwriting and
# investment income, its railroad, utilities and energy, manufacturing,
# service and retailing, finance (to 2017), Pilot (from 2023), its non-controlled
# businesses (Kraft Heinz, Occidental; from 2023), investment and derivative
# gains, and the rest. The operating businesses' earnings are the total
# less those gains, as Berkshire reads itself.
struct  EarningsByBusiness
fn      earnings_by_business
period  p
flow    quarter
from    ^Insurance ?(–|-|&#x2013;|&#8211;) ?underwriting$
to      ^Net earnings( \(loss\))? attributable to Berkshire( Hathaway)?( shareholders)?\*?$
end     first
scale   auto

insurance_underwriting                   ^Insurance ?(–|-|&#x2013;|&#8211;) ?underwriting$
insurance_investment_income              ^Insurance ?(–|-|&#x2013;|&#8211;) ?investment income$
railroad?                                ^Railroad ?\*?$ || ^BNSF$
utilities_and_energy?                    ^Utilities and energy$ || ^Berkshire Hathaway Energy\b.*$
manufacturing_service_and_retailing?     ^Manufacturing, service and retailing ?\*?$
finance_and_financial_products?          ^Finance and financial products$
investment_and_derivative_gains?         ^Investment and derivative (contract )?gains( ?/ ?losses| \(losses\))?$ || ^Investment gains( \(losses\))?$
pilot_travel_centers?                    ^Pilot Travel Centers\b.*$
non_controlled_businesses?               ^Non-controlled businesses ?\*?$
tax_cuts_and_jobs_act?                   ^Tax Cuts and Jobs Act of 2017$
impairments?                             ^Other-than-temporary impairments? of investments? in .*$
other?                                   ^Other\*?$
net_earnings                             ^Net earnings( \(loss\))? attributable to Berkshire( Hathaway)?( shareholders)?\*?$

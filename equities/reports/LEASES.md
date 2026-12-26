# Leases as debt: the term structure of rents

2026-12-08

*Code: `equities::leases`; studies: `examples/lease_terms.rs`, `examples/lease_debt.rs`.*

A lease is debt. The tenant owes a fixed stream of payments for a fixed term, just as a bond's issuer does, and since ASC 842 (2019) companies carry their leases on the balance sheet as liabilities, discounted at their own borrowing rate. So rents should have a term structure the way yields do: a price per month for each length of commitment. This report reads that structure from both sides: landlords quoting apartments at every term, and companies reporting what they owe on their own leases.

## The landlords' side: rents by term

Equity Residential and AvalonBay quote every available unit at every term they offer, on their own pages. AvalonBay offers 2 to 24 months, unfurnished and furnished, for each move-in day of the next weeks. For each unit and move-in day, each term's monthly rent is compared with the same unit's 12-month rent. That gives a premium, the way a yield is read against a benchmark.

**California, December 8 (about 14,000 premiums, 191 pages):**

| term | median premium over 12 months |
|---|---|
| 2–4 months | +15% |
| 5 months | +11% |
| 6–7 months | +9% |
| 8–9 months | +20% |
| 10–11 months | +0–4% |
| 13–24 months | −3% to +2% |

The curve slopes the other way from bonds. A borrower usually pays more to borrow longer; a tenant pays more to commit for less. The landlord's risk isn't inflation or default; it's the unit standing empty when the lease ends, and the cost of turning it over.

The bumps are the season. From a December move-in, a 6–7 month lease ends in June or July, when the most renters are looking, so the landlord barely charges for it. An 8–9 month lease ends in August or September, as the season fades, and costs more than a 3-month lease. In Denver, Equity Residential quotes 6 and 7 months at the 12-month price and charges a premium again at 8. At Fremont, AvalonBay quotes a two-bedroom at $5,505 for 2–5 months, falling to $5,105 at 7, back to $5,360 at 8, and $3,690 at 12.

**The season, fitted.** Each premium is modeled as a term's part plus a part for the month the lease ends, fitted by least squares (`leases::season`). Ending in February or March comes out cheapest (about −4% against the average month), and August through December dearest (+2–3%). This is weak so far: the quotes move in over only five months, so a lease's length nearly fixes the month it ends. Each Sunday's reading adds move-in months, and the split will sharpen as the readings span a year.

**Forward rents.** Like forward rates: a 3-month lease at R₃ and a 12-month lease at R₁₂ imply that months 4–12 are priced at (12·R₁₂ − 3·R₃)/9. At Fremont that's $3,085, about 16% under the 12-month rent. That discount is what the landlord gives up to avoid leasing the unit again in March. It's the cleanest single measure of the lease term premium, and it is tracked weekly.

**Inverted curves happen.** eaves Mission Viejo quotes one-bedrooms 8% *cheaper* for 3 months than for 12 (a lease starting mid-December ends in mid-March, ahead of the spring season). In the same weeks, The Cleo (Koreatown) and Sakura Crossing (Little Tokyo) charge nothing extra for 3 months.

**Not every landlord sells short leases.** Most of Equity Residential's California properties quote 12 months only, unlike its Boston, D.C. and Denver properties, which quote 3–11 months at a 20–25% premium. Most of AvalonBay's California communities quote every term.

**The cheapest 3-month leases, December 8** (unfurnished, California):

| property | | rent, 3 months | 12 months |
|---|---|---|---|
| Sakura Crossing, Little Tokyo | studio | $1,077 | $1,077 (possibly an income-restricted unit) |
| The Cleo, Koreatown | 1 bed | $2,247 | $2,247 |
| eaves Los Feliz | 1 bed | $2,365 | $2,195 |
| eaves Mission Viejo | 1 bed | $2,595 | $2,835 |
| eaves Cerritos, Artesia | 1 bed | $2,625 | $2,240 |

The app's Short leases screen maps them, with Airbnb's monthly stays (22,874 in California, from Inside Airbnb's September snapshots), and tracks the cheapest and median each week.

## The tenants' side: lease liabilities as bonds

Every 10-K's lease note has a maturity table: payments due in years 1 to 5 and after, the undiscounted total, the liability (their present value), and the weighted-average discount rate. Read as a bond, the table gives a yield (the rate discounting the payments to the liability) and a duration.

**Every lessee at the end of 2025** (EDGAR's frames: 2,582 companies whose tables add up):

- $972bn of operating lease debt.
- Median duration 2.8 years.
- Median discount rate 6.0%, about **2.4 points over Treasuries** of the same duration (3.5–3.7% then).

| duration | median rate | spread over Treasuries | lessees |
|---|---|---|---|
| under 2 years | 6.6% | +3.1 | 574 |
| 2–3 | 5.9% | +2.4 | 868 |
| 3–4 | 5.5% | +1.9 | 571 |
| 4–5 | 5.9% | +2.2 | 268 |
| 5–7 | 6.1% | +2.3 | 167 |
| 7–10 | 5.5% | +1.6 | 76 |
| over 10 | 5.5% | +1.1 | 58 |

The spread falls with duration, as in credit: long leases are signed by the strongest tenants. The cheapest are the large cloud companies, which borrow their space at Treasury rates: Amazon ($89bn at 3.7%, +0.05) and Alphabet ($16bn at 3.6%, +0.02). Meta pays +0.6 and NVIDIA +0.7. CoreWeave pays 10.0%, 6.3 points over: the price of an AI data-center company's credit, set in its leases.

Caveats:
- The frames match facts by date. For companies whose fiscal year doesn't end in December (Microsoft, Apple, FedEx), the table and the liability come from different filings and are left out. Reading each company's own 10-K fixes this.
- One filer (BWX Technologies, $44bn) is almost certainly mis-scaled in its XBRL.
- The implied yields run about 0.6 points above the reported rates. That comes from the assumptions here: payments mid-year, and the years after five spread at year five's pace.

## Next

- Weekly readings, until the season separates from the term.
- More landlords: Essex refused automated requests (HTTP 429); UDR and Camden.
- Each company's lease debt beside its bonds, from its own filings, over time.

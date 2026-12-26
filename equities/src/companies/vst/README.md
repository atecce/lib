# Vistra (VST)

Notes from 2026-12-26: Vistra's statements by XBRL element
(`src/companies/vst/`), one of the physical chain's companies: what
generates the power and sells it.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl vst
cargo test -p equities --lib vst
```

## Who it is

A power generator and retailer based in Irving, Texas: the largest
generator in ERCOT, with gas, coal, solar and batteries in PJM, New York,
New England and California, and nuclear since it bought Energy Harbor
(three plants in Ohio and Pennsylvania) in March 2024. It sells their
power to the grid and, through TXU Energy and other brands, to homes and
businesses. It was the competitive half of Energy Future Holdings (Texas
Competitive Electric Holdings, TCEH), which emerged from bankruptcy on
October 3, 2016 as Vistra Energy; it merged with Dynegy on April 9, 2018
and renamed itself Vistra Corp. in 2020. Its nuclear and renewables
business (Vistra Vision) had a minority holder from 2024 until Vistra
bought it out.

## One registrant

Its 10-Qs and 10-Ks are Vistra Corp.'s alone: no subsidiary co-files
under its CIK, and its statement pages carry no registrant axis. The
cover page's only legal-entity member is an exchange listing.

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "Statements of Consolidated Income (Loss)" to 2019 and in 2020's second 10-Q, "Statements of Operations" otherwise |
| Balance sheet | each quarter's end, "Consolidated Balance Sheets" |
| Cash flows | the year to date, "Statements of Consolidated Cash Flows" to 2019, "Statements of Cash Flows" from 2020 |

The titles are anchored (`$`) so the comprehensive income page, and a
note where a statement page were missing, can't match.

The statements run from its first 10-Q (the quarter to March 31, 2017) to
the latest cached (September 30, 2026): thirty-nine filings, every one
read, no warnings.

Tested: operating income is revenue less its expenses; income before
taxes, net income, Vistra's own net income and what's left to common
stock follow; assets are liabilities, the redeemable minority interest
and equity; equity's parts add to Vistra's own, and its own and the
minority's to the total; the cash flows add to the change in cash, and
the year's starting cash and the change to the period's end.

## Where it starts

`generated.txt` reads from 2017 (`since`), its first periodic report: the
company registered its stock with the SEC in 2017 and filed no 10-K for
2016. The 2017 filings and the 2018 10-K print the predecessor's 2016
columns (TCEH's, to October 2, 2016) beside their own, on the scenario
axis (`StatementScenarioAxis`, members Successor and Predecessor). The
reader takes each filing's own period, so no predecessor column reaches
a statement. But it takes the axis's member into the field name, so
2017's own figures, on the Successor member, are fields of their own:

- 2017's income statements and cash flows are `..._successor` fields
  (`revenue_successor`, `profit_loss_successor`); the plain fields are
  None. None of the successor fields is an item, so 2017's revenue,
  income and cash flows are not in the book (`filed_reported`); its
  balance sheets, on no axis, are.
- The 2018 10-K tags most lines both ways and some only on the member
  (`unrealized_gain_loss_on_commodity_related_derivatives_successor`):
  the plain fields add up and are the items.
- A cash-flow line labeled "Cash and cash equivalents - ending balance
  (Predecessor)" in the 2018 10-K is Vistra's own year end, not the
  predecessor's: a label, not a leak.
- The bankruptcy's lines (reorganization items, fresh-start reporting's
  loss, debtor-in-possession fees) are fields because the 2017 filings
  print them for 2016; in every statement read they are zero or absent.

Dynegy's merger (April 2018) was an acquisition, not a new reporting
entity: no recast, the balance sheet roughly doubles at June 30, 2018
(`cash_acquired_from_acquisition`).

## Derivatives

Vistra hedges most of its generation forward, and the unrealized gains
and losses on those hedges are inside revenue and fuel and purchased
power costs, not lines of their own (2017's filings alone print "Net gain
from commodity hedging and trading activities", zero or near it). The
lines are read as filed, so revenue and fuel costs swing with forward
prices: the second quarter of 2022's revenue is $1,588 million, the
third's $5,146 million; the first quarter of 2021, Winter Storm Uri's,
has fuel and purchased power at $4,745 million against $3,207 million of
revenue. The cash flows' "Unrealized net (gain) loss from mark-to-market
valuations of commodities" (`unrealized_gain_loss_on_commodity_related_derivatives`)
is the year to date's swing.

## Known gaps

- Expenses and the tax are signed as they add, not as costs: the tests
  add them.
- Equity, the item (`stockholders_equity`), is Vistra's own from 2018's
  second quarter (`StockholdersEquity`), with the total in
  `stockholders_equity_total_equity`; before, with no minority, the total
  (`StockholdersEquityIncludingPortionAttributableToNoncontrollingInterest`),
  the same figure. The 2018 10-K is the exception: its page labels both
  "Total equity" and the minority "Stockholders' equity", and the item
  field holds the total ($4 million more), Vistra's own going to
  `total_equity`. The test sorts the three cases.
- Net income, the item (`net_income`), is NetIncomeLoss (Vistra's own)
  to 2021; from 2022, with preferred stock outstanding, it is
  `NetIncomeLossAvailableToCommonStockholdersBasic`, after the preferred
  dividends, and Vistra's own is `net_income_loss`. A series of the item
  changes meaning in 2022.
- Net income of the whole is `ProfitLoss` to 2025; 2026's 10-Qs, with no
  minority left, print only NetIncomeLoss, and tag income before taxes
  `IncomeLossAttributableToParent` (`income_loss_attributable_to_parent`),
  not the pre-tax element.
- Interest is `InterestExpense` to 2024's first quarter,
  `InterestExpenseNonoperating` from its second (one item, one field); in 2018's first quarter it is
  `InterestIncomeExpenseNet` and positive (`net_interest_income`), gains
  on its interest rate swaps exceeding the interest.
- The tax receivable agreement's line is `AccretionExpense` in 2017,
  `vistra:ImpactsOfTaxReceivableAgreement` after; other income and
  deductions change elements (`OtherNonoperatingIncome`,
  `OtherNonoperatingExpense`, `OtherNonoperatingIncomeExpense`). The test
  adds whichever there are.
- The minority's share of net income is printed as a "Less:" whose sign
  the page doesn't mark; the test accepts either.
- Labels with an em dash (`&#8212;`, "Cash and cash equivalents &#8212;
  ending balance") come through with "8212" in the field name
  (`..._cash_and_cash_equivalents8212_ending_balance`), and the period's
  ending cash is three fields as its label changed (with "current and
  noncurrent" from the 2025 10-K, "(Successor)" in the 2018 10-K). The
  same in a two-axis member label: 2017's
  `acquisitions_net_of_cash_acquired_successor_lamar_and_forney_acquisition8212_net_of_cash_acquired`.
- Acquisitions by member are fields of their own
  (`acquisitions_net_of_cash_acquired_energy_harbor`,
  `..._lotus_acquisition`), beside the plain line that carried Energy
  Harbor in 2024's filings.
- The amended 2018 10-K and 2019 first-quarter 10-Q (10-K/A, 10-Q/A) are
  not cached and not read; the originals are.
- Revenue by segment (Retail, Texas, East, West, Sunset, Asset Closure,
  and the segments' changes over time) is not read: the segment note's
  page ("Segment Information (Details)", from the 2023 10-K "Segment
  Information - Schedule of Segment Reporting Information, by Segment
  (Details)") is not in any cached filing, nor the revenue note's
  disaggregation. The cache holds each filing's first pages, to the
  statements.
- Generation by fuel, capacity, retail customer counts, and the nuclear
  production tax credit are in the filings' prose and tables, not read.

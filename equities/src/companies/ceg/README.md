# Constellation Energy (CEG)

Notes from 2026-12-26: Constellation Energy's statements by XBRL element
(`src/companies/ceg/`), one of the physical chain's companies: what
generates the power.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl ceg
cargo test -p equities --lib ceg
```

## Who it is

The largest operator of nuclear plants in the US (most in PJM, New York
and Illinois), with gas, hydro, wind and solar beside them. It sells
their power and natural gas to the grid, to utilities and to businesses,
among them data centers. It was Exelon's generation business (Exelon
Generation) until February 1, 2022, when Exelon spun it off. It bought
Calpine, the largest US owner of gas plants: its own segment from 2026's
first 10-Q.

## Two registrants

Its 10-Qs and 10-Ks are combined filings of two registrants: Constellation
Energy Corporation, the listed company, and its subsidiary Constellation
Energy Generation, LLC (Exelon Generation renamed), which owns the plants.
Each statement is filed twice, on two report pages: the Corporation's,
whose short names end ", Parent" ("Consolidated Balance Sheets, Parent"),
and Generation's, the same names without it. `generated.txt` names the
", Parent" pages. The two are close (Generation has no common stock, a
member's equity instead), so the test
`it_reads_the_corporation` checks every balance sheet read has common
stock.

The Corporation's balance sheet page in 2022's first two 10-Qs and its
2022 10-K also carries Generation's figures, on the registrant axis
(`dei:LegalEntityAxis`, member Constellation Energy Generation, LLC): they
come through as their own fields, `..._constellation_energy_generation_llc`,
none of them an item. The rows without a member are the Corporation's.

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "Consolidated Statements of Operations and Comprehensive Income, Parent" |
| Balance sheet | each quarter's end, "Consolidated Balance Sheets, Parent" |
| Cash flows | the year to date, "Consolidated Statements of Cash Flows, Parent" |
| Revenue by segment | each quarter from the 2024 10-K, the segment note's "Segment Information - Generation Total Revenues (Details)" (`filed_segments.rs`) |

The statements run from the Corporation's first 10-Q (the quarter to
March 31, 2022) to the latest cached (September 30, 2026): nineteen
filings, every one read, no warnings. The segments run from December 31,
2024 to September 30, 2026: eight filings.

Tested: operating income is revenue less operating expenses plus gains on
sales; income before taxes, net income and the Corporation's own net
income follow; assets are liabilities and equity; equity's parts add to
the shareholders'; the cash flows add to the change in cash, and the
year's starting cash and the change to the period's end; the segments add
to revenue, which is the income statement's.

## The spin-off

`generated.txt` reads from 2022 (`since`). The cache's first filing, the
2021 10-K (filed February 2022, just after the spin-off), has only
Generation's statements, as Exelon's subsidiary: no ", Parent" page, and
another registrant's books. The 2022 10-Qs print the 2021 quarters
beside their own, Generation's under Exelon (no shares, related-party
lines with Exelon's utilities); the reader takes each filing's own
period, so none of them reaches a statement. What 2022 brings:

- Revenue and expenses with Exelon's companies, "from affiliates", are
  lines of their own from 2022 to 2023's first 10-Q
  (`revenue_from_related_parties`,
  `related_party_transaction_purchases_from_related_party` and others),
  then by the related-party axis to the 2024 10-K
  (`revenue_nonrelated_party`, `revenue_affiliated_entity`, zero by
  then), then gone.
- 2022's balance sheets print a zero "Predecessor Member's Equity"
  (`members_capital`); the test adds it to equity's parts.
- Q1 2022's income statement keeps Generation's wording ("attributable to
  membership interest") for the Corporation's net income.

## Known gaps

- Expenses are printed as costs and the tax as an expense, but interest
  and the other deductions as they add; the 2022 "Interest expense to
  affiliates" is printed unsigned though it is deducted. The test adds the
  total of other income and deductions, not its parts.
- Equity, the item, is total equity including the noncontrolling
  interests (the reader takes the last of equity's elements); the
  Corporation's own is `total_shareholders_equity`.
- The minority's share of net income is printed with no sign the page
  marks; the test accepts either.
- Net income is `ProfitLoss` twice on the page, in the income statement
  and atop comprehensive income: the second a field per wording
  (`profit_loss_net_income_loss`, `..._net_loss`, `..._net_loss_income`,
  `..._net_income`), all Options, all equal to `profit_loss`.
- The 2022 10-K's balance sheet carries the variable interest entities'
  assets and liabilities (of which, on the VIE axis) as fields of their
  own, `..._variable_interest_entity_primary_beneficiary`, and Generation's
  in three 2022 filings (above): about seventy fields, mostly empty, kept
  as read and not tested.
- The segment page before the 2024 10-K is a matrix (segments by
  external, intersegment, contract and other revenue, with natural gas a
  column of its own) that the reader takes apart into fields
  that change meaning from filing to filing: left out (`since` 2024-12-31
  for `filed_segments.rs`).
- On the segment page from the 2024 10-K through 2025, the plain member
  fields (`revenue_mid_atlantic`) are revenue from contracts with
  customers and the totals are `..._total_operating_revenues`; in 2026
  the plain fields are the totals. The breakdown takes the total where
  there is one.
- The 10-Ks' segment member "Other Power Regions" ends in a non-breaking
  space (`&#160;`) the reader turns into "160" (Elemental.pm's two-axis
  member label isn't passed through `text()` before it is camel-cased):
  `revenue_other_power_regions160` and
  its fellows beside the 10-Qs' `revenue_other_power_regions`. One line in
  the breakdown.
- The segment page's purchased power and fuel and the revenue net of it
  (RNF, the measure Constellation manages by) by segment come through,
  thirty-odd fields, kept as read and not in the breakdown.
- Cash at the period's end is the beginning's element with the end's
  label, a field of its own with a long name.
- Megawatt-hours generated, capacity factors, nuclear fleet size, and the
  data-center contracts (Microsoft's Crane restart, Meta's Clinton) are in
  the filings' prose and tables, not read.

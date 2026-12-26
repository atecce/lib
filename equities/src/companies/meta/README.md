# Meta Platforms (META)

Notes from 2026-12-26: Meta Platforms' statements by XBRL element
(`src/companies/meta/`), one of the physical chain's companies: who
spends on data centers.

```sh
EDGAR_CACHE=~/.cache/edgar perl equities/perl/regenerate.pl meta
cargo test -p equities --lib meta
```

## Who it is

Facebook, Instagram, Messenger and WhatsApp, paid for by advertising (the
Family of Apps segment), and Reality Labs (Quest headsets, Ray-Ban Meta
glasses and their software), which loses billions a quarter. Listed on
Nasdaq in May 2012 as Facebook, Inc. (FB); renamed Meta Platforms, Inc. on
October 28, 2021, its ticker META from June 2022. One CIK, 1326801,
throughout, so one cache directory.

It is here for its capital spending: servers, network gear and the
buildings of its data centers, much of it now for AI training and
inference. The property note's page gives its property and equipment by
kind each quarter, construction in progress (data centers being built)
among them, and the cash flow statement its purchases of property and
equipment every period.

## What's read

| | |
|---|---|
| Income statement | each quarter (a 10-K's twelve months), "statements of income" |
| Balance sheet | each quarter's end |
| Cash flows | the year to date, "statements of cash flows" (anchored) |
| Revenue by region and by what it sells | each quarter from 2018, the revenue note's "Disaggregation of Revenue (Details)" (`filed_revenue.rs`) |
| Segments' revenue and income from operations | each quarter from the 2021 10-K, the segment note's "Segment Information of Revenue and Income (Details)" (the 10-Ks': "Segment Revenue and Income for Operations") (`filed_revenue.rs`) |
| Property and equipment by kind | each quarter's end from the 2020 10-K, the property note's page (`filed_property.rs`) |

The statements run from the 10-Q for the quarter to June 30, 2015 to the
latest cached (September 30, 2026): 46 filings, every one read, no
warnings. The revenue pages: 35 filings from the first 10-Q of 2018; the
segments: 20 from the 2021 10-K; property and equipment: 24 from the 2020
10-K. Every page the specs name is in the cache.

Tested: costs and expenses are the four lines' sum; income from
operations, income before taxes and net income follow; equity's parts add
to equity, and assets are liabilities and equity; the cash flows and the
exchange rates' effect add to the change in cash, and the year's start
and the change to its end; capital spending is there every period. The
regions add to revenue, and so does what it sells, each the income
statement's; the two segments add to revenue and to income from
operations, each the income statement's, and each segment's revenue less
its costs is its income where the page splits them; the property's kinds
add to the gross, the gross less depreciation is the net, which is the
balance sheet's.

## Where it starts, and why

The cache has every 10-Q and 10-K from the IPO (the 10-Q for the quarter
to June 30, 2012). The reader scales a page by its title's "$ in
Millions"; Facebook's report pages through the first 10-Q of 2015 were
rendered the older way, "(USD $) In Millions, except Per Share data",
which it doesn't recognize, so it would take their millions for dollars
(revenue of $1,184 for the quarter to June 2012). `generated.txt` starts
at 2015-06-30, the first filing rendered "$ in Millions".

2015 and 2016's 10-Qs title their pages "... (UNAUDITED)": the title
patterns are anchored with it optional. The name change in 2021 changes
no statement's title, and the 2021 10-K still files its own elements
under the `fb` prefix; from the first 10-Q of 2022 they are `meta`'s. A
field is named by the element without its prefix, so none splits; but a
field's element, as `crate::lines` gives it, is the first filing's, so
twenty of `filed.rs`'s still say `fb:` for what is now `meta:`.

## The revenue page

From 2018 (ASC 606) the revenue note gives revenue by where its
customers, the advertisers, are by their addresses (the United States and
Canada, Europe, Asia-Pacific, the rest of the world; not the users'
geography of its earnings releases) and by what it sells: advertising, and "payments and other fees"
(`revenue_paymentsand_other_fees`) to the third 10-Q of 2019, then "other
revenue" (`revenue_service_other`). From the 2021 10-K Reality Labs'
revenue is a line of its own and other revenue is the Family of Apps'
alone; before, Oculus's sales were in other revenue. The breakdown's
product lines are advertising, the two other-revenue names and Reality
Labs: each quarter they add to revenue, but other revenue means less
from 2021's last quarter.

Before 2018 the geography note's page gives the United States and the
rest of the world only, under member names that from 2018 mean other
things (the "rest of the world" then everything outside the United
States, after outside the other three regions): left out (`since` 2018).

The United States, a part of the United States and Canada (a footnote in
the 10-K), is printed each quarter to 2023, then only in the 10-Ks: a
line within its region. China (`revenue_cn`), a footnote to Asia-Pacific
in the 2023 and 2024 10-Ks, is a line within that. The 2025 first 10-Q's
"revenue subject to change in sales arrangements" (United States and
Canada) and the 2018 10-K's concentration percentage come through as
fields, unused.

## Segments

Family of Apps and Reality Labs from the 2021 10-K. The page's quarter
column is its own quarter, its 10-K's the year. From the 2024 10-K
(ASU 2023-07) it gives each segment's employee compensation and other
costs, printed as negatives; the test subtracts their magnitudes. The
severance cost and positions eliminated, printed in the 2026 10-Qs' nine
months, come through as fields (filled only in the second quarter's, its
three months' column).
The breakdown takes segment revenue from this page, region and kind from
the revenue page, so a series is never counted twice.

## Property and equipment

Land, servers and network assets, buildings, leasehold improvements,
equipment and other, construction in progress, and the finance leases'
right-of-use assets add to the gross (PropertyAndEquipment::kinds). Two
kinds were renamed: "network equipment" (2020 10-K and 2021's 10-Qs)
became "servers and network assets" in the 2021 10-K, and "computer
software, office equipment and other" became "equipment and other". Each
name is its own field; `servers_and_network_assets()` and
`equipment_and_other()` take whichever a filing has. The 10-Ks and the
10-Qs from the 2022 10-K through the first of 2024 file servers and
network assets under another member,
`ServersAndNetworkAssetsComponentsStoredBySuppliersMember`, with the same
wording: a third field, `..._servers_and_network_assets_components_stored_by_suppliers`.

From the 2020 10-K to the 2026 third quarter, construction in progress
grew from $11.3 billion to $89.5 billion and servers and network assets
(as network equipment) from $22.0 billion to $133.6 billion, as filed.

Not read: the 2019 10-K's page prints both years' balances under its
first column, 2019's under the elements that include finance leases and
2018's under the older ones (each kind twice, the second named by its
wording), so the reader's 2019 has no `property_and_equipment_net`; the
pages before it (from 2015) have network equipment, computer software and
the rest, and no finance leases until 2019. `since` 2020-12-31 leaves
them out. Depreciation expense (the year's, in the 10-Ks and some 10-Qs;
of network equipment, or servers and network assets, in the 2020 and 2021
10-Ks) comes through as Options, unused.

## Known gaps

- **Net income, 2015 to the 2020 10-K.** The income statement then prints,
  below net income, "Net income attributable to Class A and Class B
  common stockholders" (`NetIncomeLossAvailableToCommonStockholdersBasic`),
  net income less the participating securities' few million. Both are
  the net income item's elements and the reader takes the last for the
  item, so `net_income` there is the stockholders' share and net income
  itself `net_income_loss`. The book's net income is that share in those
  filings. From 2021 `net_income` is net income.
- Its property and equipment on the 2019 10-K's balance sheet is
  `property_plant_and_equipment_and_finance_lease_rightof_use_asset_after_accumulated_depreciation_and_amortization`,
  not `property_and_equipment_net` (a None there); the other filings use
  the latter.
- Common stock and additional paid-in capital are two lines through the
  2025 10-K and one (`common_stocks_including_additional_paid_in_capital`)
  from the first 10-Q of 2026.
- Cash at the period's end is the beginning's element with the end's
  label: a field per wording (four of them, the cash and cash equivalents
  through 2017, with restricted cash from 2018), and the reconciliation's
  total another few.
- The 10-K/As for 2014 and 2015 aren't read (the reader takes 10-Ks and
  10-Qs only).
- Capital expenditure guidance, data-center counts and megawatts, and the
  Hyperion and Prometheus campuses and their financing (the 2025 Blue Owl
  joint venture) are in the filings' prose, not read.

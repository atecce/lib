# What companies spend on people

2026-12-07

Companies: AAPL, NVDA, META, GOOGL, MSFT, AMZN, INTU, CRM, NOW, WDAY, OKTA, DDOG, CRWD, NET, ADBE, ADSK, ORCL, SNPS, CDNS, PLTR, HOOD

No accounting standard requires a company to report what it pays its people. Two securities rules come close. Since November 2020, a 10-K must describe its "human capital", including the number of employees (Regulation S-K, Item 101(c)). Since 2018, a proxy statement must give the median employee's annual total compensation and its ratio to the chief executive's (Item 402(u), the Dodd-Frank pay ratio). Median pay times headcount is a first, rough measure of what a company spends on labor. Stock-based compensation, which the cash-flow statement does report, shows how much of that is paid in shares.

The figures here are read by lib's `equities::labor` from each company's own filings: the latest 10-K's headcount, the latest proxy's median pay, and the latest fiscal year's revenue, stock pay and operating income.

| Company | Employees | Revenue per employee ($k) | Stock pay per employee ($k) | Median pay ($k) | Median × headcount, % of revenue | Stock pay, % of revenue | Operating margin % |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NVDA | 42,000 | 5,141 | 152 | 282 | 5 | 3 | 60 |
| AAPL | 167,000 | 2,867 | 83 | 139 | 5 | 3 | 33 |
| META | 78,865 | 2,548 | 259 | 388 | 15 | 10 | 41 |
| GOOGL | 190,820 | 2,111 | 131 | 311 | 15 | 6 | 32 |
| MSFT | 223,000 | 1,488 | 56 | 215 | 14 | 4 | 47 |
| HOOD | 2,900 | 1,542 | 105 | 194 | 13 | 7 | |
| INTU | 18,600 | 1,153 | 111 | 232 | 20 | 10 | 27 |
| PLTR | 4,429 | 1,010 | 154 | 235 | 23 | 15 | 32 |
| ADBE | 31,360 | 758 | 62 | 236 | 31 | 8 | 37 |
| ADSK | 14,300 | 504 | 55 | 148 | 29 | 11 | 22 |
| CRM | 83,334 | 498 | 42 | 167 | 33 | 8 | 20 |
| ORCL | 141,000 | 478 | 34 | 86 | 18 | 7 | 31 |
| OKTA | 6,366 | 459 | 85 | 205 | 45 | 19 | 5 |
| NOW | 29,187 | 455 | 67 | 205 | 45 | 15 | 14 |
| WDAY | 21,000 | 455 | 77 | 219 | 48 | 17 | 8 |
| CRWD | 10,698 | 450 | 103 | 178 | 40 | 23 | −6 |
| DDOG | 8,100 | 423 | 93 | 206 | 49 | 22 | −1 |
| NET | 5,156 | 420 | 88 | 156 | 37 | 21 | −10 |
| CDNS | 13,800 | 384 | 33 | 109 | 28 | 9 | 28 |
| SNPS | 28,000 | 252 | 32 | 94 | 37 | 13 | 13 |

## What it says

- **The seat-and-workflow software companies are, mostly, their payroll.** Workday, ServiceNow, Okta, Datadog, CrowdStrike and Cloudflare each bring in about $420,000–$460,000 of revenue per employee. They pay a median employee $156,000–$219,000 a year, so median pay times headcount comes to 37–49% of revenue. Their stock pay adds 15–23% of revenue on top, and their operating margins are between −10% and 14%. Little of the revenue is left after the people who produce it.
- **The chip and platform companies are not.** NVIDIA brings in $5.1 million per employee and Apple $2.9 million, and labor by the same measure is 5% of revenue. At NVIDIA the people who designed the asset are well paid (a median of $282,000), but there are few of them relative to what the asset earns.
- **Within software, the spread is revenue per head, not pay.** Intuit, Adobe and Workday pay their median employee about the same, $219,000–$236,000. Intuit brings in $1.15 million per employee and Workday $455,000. The thesis in "One developer and Claude" is about that denominator: if a few engineers with AI can produce what many do now, revenue per employee is what should rise, at the companies that cut, or at the ones that replace them.
- **Stock pay is the hidden half.** At CrowdStrike, Datadog and Cloudflare, stock pay is a fifth or more of revenue, more than their operating margin. Operating cash flow adds it back, which is why their cash flows look far better than their income.

## Cautions

- **The median is not the mean.** A company with many lower-paid employees abroad, or in support and sales, has a median below its engineers' pay. Mean pay, and so total labor cost, is higher.
- **Median pay counts what the proxy counts:** salary, bonus and the year's stock grants, at grant value, but not benefits or payroll taxes, which add perhaps a fifth. "Median × headcount" mixes cash and stock, so it overlaps the stock pay column. It's a scale, not an accounting.
- **The years differ:** a 10-K's headcount date, a proxy's fiscal year and the revenue's fiscal year are close but not the same.
- **Not every filing reads:** 279 of 350 proxy statements gave the reader a median pay. Cadence, ADP and Veeva phrase theirs in ways it misses, and Take-Two's and GoDaddy's latest are blank here.

## What would show the thesis

- [ ] **Revenue per employee** at the seat-sellers (CRM, NOW, WDAY, ADBE, INTU) rises by a fifth or more over the next two years. They are doing more with fewer people.
- [ ] **Headcount falls while revenue holds,** in the 10-Ks to come: Intuit announced a 17% cut in 2026, and the next 10-K will show it.
- [ ] **Stock pay as a share of revenue** falls at the infrastructure names as they mature, or it doesn't, and their margins stay thin.

## Sources

- Headcounts: each company's latest 10-K, Item 1 (human capital); median pay and pay ratios: each latest DEF 14A (pay ratio disclosure); read by `equities::labor`.
- Revenue, stock-based compensation, operating income: this repository's store (EDGAR filings), latest fiscal year, to 2026-12-04.

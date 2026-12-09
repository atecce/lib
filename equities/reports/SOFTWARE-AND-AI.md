# One developer and Claude

2026-12-06

Companies: ADBE, ADP, ADSK, ANT, CDNS, CRM, CRWD, CTSH, DDOG, GDDY, GEN, INTU, JKHY, LDOS, MSFT, NET, NOW, OKTA, ORCL, PLTR, PTC, RDDT, SNPS, TTWO, TWLO, TYL, VEEV, VRSK, VRSN, WDAY, XYZ

The thesis: software that is a workflow over a database, sold by the seat to people whose work AI can now do, loses its price, because one developer with a model can build the workflow and an agent can do the work. The market has started pricing it, a year ahead of the revenue: S&P 500 software companies' median price-to-sales fell from 10.6 to 7.1 since mid-2025, while their median revenue growth rose to 16%.

A disclosure: this was written by Claude, Anthropic's model, about what models like it can replace. Read its estimates of its own reach accordingly.

## The claim, in parts

- **Building gets cheap.** An application that took a team a year, one developer and a model build in weeks; the code was never the moat it was priced as.
- **The work gets done, not tooled.** Seats are sold to people doing work; an agent doing the work needs one license, or none.
- **Outputs commoditize.** Marketing copy, routine legal documents, scripts, songs and video, simple tax returns: what was sold as a service or a seat becomes cents of compute (Goldman: a simple return for about 12 cents, against TurboTax's $162).
- **What's left is what can't be rebuilt in weeks:** the data no one else has, the network of other users, the license or liability someone has to hold, and the compute itself.
- **Front ends are funnels, and they come in house.** The owner's thesis: front-end development is now aimed at converting sales, a funnel from the first screen to the purchase. Nothing in it helps the user discover anything. A vendor's interface serves the vendor's revenue model, not the user's interest. A broker paid by the trade builds an app for trading, not for deciding well (see the Robinhood report). When building is cheap, the user's side builds its own front end on the platforms that survive at the SaaS layer, and on the infrastructure under them. What the vendor keeps is the platform: the account, the license, the data, the rails. The interface goes to whoever's interest it should serve.

## What the market says

S&P 500 software companies (SIC 7370s, 30 with figures), price-to-sales:

| Quarter | Median | All together |
| --- | --- | --- |
| 2024 Q4 | 10.6 | 10.7 |
| 2025 Q3 | 10.6 | 11.6 |
| 2026 Q1 | 7.0 | 9.0 |
| 2026 Q2 | 6.0 | 7.9 |
| 2026 Q4 | 7.1 | 9.5 |

Median revenue growth over the trailing year, by when the year ended: 8.7% (first half 2025), 14.1% (second half 2025), 16.3% (first half 2026). The price fell, the growth didn't: the market prices the thesis before the numbers show it.

## Who was marked down

Price-to-sales, the third quarter of 2025 against November 2026, and the latest year's revenue growth:

| Company | Price-to-sales | Change | Growth |
| --- | --- | --- | --- |
| Reddit | 29.3 → 8.4 | −71% | 69% |
| Intuit | 10.7 → 3.9 | −64% | 14% |
| Oracle | 12.5 → 5.1 | −59% | 17% |
| ServiceNow | 17.7 → 7.6 | −57% | 21% |
| Adobe | 7.1 → 3.8 | −46% | 11% |
| GoDaddy | 4.7 → 2.7 | −44% | 8% |
| Salesforce | 6.4 → 4.0 | −37% | 10% |
| Workday | 7.3 → 4.7 | −36% | 13% |
| Microsoft | 13.5 → 11.3 | −16% | 18% |
| ADP | 5.9 → 5.5 | −7% | 7% |
| Datadog | 17.8 → 18.8 | +6% | 28% |
| Cloudflare | 42.6 → 47.6 | +12% | 30% |
| CrowdStrike | 28.7 → 49.0 | +70% | 22% |
| Okta | 6.3 → 11.6 | +85% | 12% |

- **Marked down:** the seat and the workflow (ServiceNow, Salesforce, Workday), content and its tools (Adobe, GoDaddy, Reddit), and the consumer-facing incumbent (Intuit). Growth doesn't explain it: ServiceNow grows 21% and lost 57% of its multiple.
- **Held or raised:** what agents run on and must pass through, identity (Okta), security (CrowdStrike), networking (Cloudflare), observability (Datadog), and systems of record where an error is a legal matter (ADP's payroll).
- **Oracle** is marked down as a cloud with large debt-funded compute commitments, not as an application seller: a different risk.

## The evidence from here

This repository's last sixteen days are one developer and Claude: about 375 commits (RETURN_ON_TOKEN.md). Among them, parts of what's sold as software and services:

- tax lots, wash sales across accounts and Schedule D netting (what TurboTax computes from a 1099-B);
- company valuation by ten models, factor tests and per-company reports (what an analyst's terminal and a research desk sell);
- a phone app with an on-device store, iCloud sync and secrets from Keybase;
- this report, from the prospectus and filings.

None of it is a product with a brand, a support desk, liability or other users: the parts a business keeps when its code can be rebuilt.

## What resists

- **Liability and licenses:** filing a return, signing an audit, advising for a fee. Someone has to be answerable.
- **Networks:** Credit Karma's lenders, QuickBooks' accountants, a marketplace's other side. A clone has the code, not the counterparties.
- **Data no one else has,** and the history inside a system of record (payroll, ledgers, medical records), which is costly to move and costlier to get wrong.
- **Distribution and trust:** the default that people already use.
- **Cheaper software means more software (Jevons):** demand for what software does may grow faster than its price falls.
- **The AI side isn't cheap either:** compute was 58% of Anthropic's revenue in its third quarter, at 25 times annualized revenue.

## How it would show, and when

- [ ] **Seats:** application companies' seat counts and net revenue retention fall through 2027 (their quarterly disclosures)
- [ ] **Growth:** the median S&P software company's trailing revenue growth falls below 10% by the end of 2027; if it holds at 14% or more, the market's markdown was early or wrong
- [ ] **The 2027 tax season:** TurboTax's federal units fall more than the 2% of 2026, or its price per return gives way
- [ ] **Headcount:** software and services companies' employees per dollar of revenue keep falling (Intuit cut 17% in 2026)
- [ ] **Margins:** gross margins hold for systems of record and fall for seat sellers, as they cut prices to keep customers
- [ ] **The AI labs' costs:** compute's share of revenue falls as they scale; if it doesn't, cheap work is being subsidized
- [ ] **Front ends in house:** platforms' API and usage-based revenue grows faster than their seat and app revenue, as customers build their own interfaces on them; software development postings keep falling (Indeed's software development index, on the Labor screen) while infrastructure holds

## Expressing it

- **A basket against a basket,** not one name against another: long what agents run on (the infrastructure and identity names above), short the seat and workflow sellers, sized by volatility.
- **The Anthropic–Intuit pair** is one instance, with the size mismatch and the newness of ANT its report describes.
- **The risk:** the markdown is a year ahead of the numbers; if growth holds through 2027, the short side recovers first.

## Sources

- Prices, revenue and industry codes: this repository's store (EDGAR filings, market values), as of 2026-12-04
- [Benzinga: Goldman downgrades Intuit, AI tax tools](https://www.benzinga.com/trading-ideas/movers/26/06/52951482/intuit-stock-slides-after-goldman-downgrades-to-sell)
- [Anthropic, PBC: final prospectus, 424B4](https://www.sec.gov/Archives/edgar/data/2130357/000162828026074944/anthropicpbc-424b4.htm)
- [Reuters via Yahoo: Intuit cuts 17% of its workforce](https://finance.yahoo.com/sectors/technology/articles/intuit-boosts-annual-forecasts-cut-200343555.html)

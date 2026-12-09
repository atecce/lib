# Robinhood, a dealer in spreads

2026-12-07

Robinhood Markets is a broker-dealer (SIC 6211): Robinhood Financial introduces its customers' trades, and since 2018 Robinhood Securities clears them itself. Around those it has grown a crypto exchange (Bitstamp), a bank account, a credit card, retirement accounts and prediction markets. It charges almost nothing to trade. It earns from spreads: a cut of the market maker's spread on each order, the spread between what customers' cash and margin loans earn and what it pays them, and its own spread on crypto. That is a very old business in a new form.

## Goldman's notes, and the order flow

In 1869 Marcus Goldman, a German immigrant in lower Manhattan, began buying merchants' promissory notes, their IOUs payable in a few months, at a discount. He then sold them to banks at a slightly smaller discount, carrying the notes in the band of his hat. The difference was his. He was a dealer in commercial paper: he lent the merchants nothing of his own for long, and made the market between those who needed cash now and those who had it to lend.

Robinhood's order flow works the same way, with one step added.
- **It sells the order, not the paper.** When a customer buys a stock, Robinhood routes the order to a market maker, a wholesaler such as Citadel Securities, Virtu or Susquehanna. The market maker fills it from its own inventory, earning the spread between its bid and its ask, as Goldman earned his discount.
- **The wholesaler pays for the order.** For the right to fill it, the wholesaler pays Robinhood part of that spread. This is payment for order flow, made common by Bernard Madoff's firm in the 1980s, and it is how a broker can charge no commission.
- **Who the dealer is.** Goldman was the dealer himself. In stocks and options, the wholesaler is the dealer, and Robinhood is the one who brings it the merchants.
- **Where Robinhood is the dealer itself:**
  - crypto, where it charges a spread of its own and since 2025 owns an exchange;
  - prediction markets, at a fee per contract;
  - interest, where the cash customers leave and the margin they borrow earn more than Robinhood pays out, a bank's spread.

**Regulation.** The SEC requires brokers to report where they route orders and what they are paid (Rule 606), and to seek the best execution for each order. In 2022 it proposed making retail orders compete in auctions, which would cut the wholesalers' spread, and therefore their payment. Britain's regulator has effectively banned the payment since 2012, and the EU's 2024 revision of its market rules bans it, with national exemptions running out in 2026. Robinhood's own earnings release lists "new regulation or bans on PFOF" among its risks.

## The business

By year, in $ millions (the store's figures, from its 10-Ks):

| Year | Revenue | Net interest | Interest's share | Net income | Operating cash flow |
| --- | --- | --- | --- | --- | --- |
| 2020 | 959 | 177 | 18% | 7 | 1,876 |
| 2021 | 1,815 | 257 | 14% | −3,686 | −885 |
| 2022 | 1,358 | 424 | 31% | −1,028 | −852 |
| 2023 | 1,865 | 929 | 50% | −541 | 1,181 |
| 2024 | 2,951 | 1,109 | 38% | 1,411 | −157 |
| 2025 | 4,473 | 1,514 | 34% | 1,883 | 1,638 |

- **The swings.** The 2021 loss is mostly stock pay at the listing ($1.6bn of stock-based compensation). Rising rates carried 2022–2023: interest grew to half of revenue while trading fell. Since 2024, trading has come back and interest has fallen to a third.
- **Operating cash flow swings with customers' balances.** That is the margin book and segregated cash, not with earnings.

The third quarter of 2026, against the same quarter of 2025 (Robinhood's release, October 27, 2026):

| | Q3 2026 | Change |
| --- | --- | --- |
| Total net revenues | $1,424M | +12% |
| Transaction-based | $867M | +19% |
| · options | $399M | +31% |
| · event contracts (prediction markets) | $173M | over 6× |
| · equities | $121M | +41% |
| · crypto | $120M | −55% |
| Net interest | $415M | −9% (less securities lending, lower rates) |
| Other (Gold subscriptions, Trump Accounts) | $142M | +61% |
| Net income | $476M | −14% |
| Funded customers | 28.7M | +7% |
| Gold subscribers | 5.2M | +34% |
| Platform assets | $396B | +19% |
| Net deposits (quarter) | $15.7B | 17% annualized |
| Margin book | $22.1B | +59% |

- **The mix is turning over.** Crypto, the 2021 story, fell by more than half. Prediction markets, which barely existed a year earlier, earned more than crypto or equities, and options are still the largest line.
- **The lending book is growing fastest.** A margin book up 59% earns more when markets rise and is the first loss when they fall, which is why provisions for credit losses rose from $26M to $71M. Part of that rise is the credit card.

## Whose interest the app serves

The owner's view: Robinhood's app is built to get trades made, not to help its customers decide well on sound information and analysis. The figures above show why it would be. Transaction-based revenue was $867M of $1,424M in the third quarter, 61%, and it is paid per trade: options, event contracts, equities and crypto. Options alone brought in $399M. A broker paid by the trade is paid for activity, whatever the trades do for the customer. An interface tuned to that revenue model is a funnel. It offers the next contract, the prediction market and the options chain one tap from the home screen. Research, cost basis and wash-sale warnings live elsewhere, if at all.

This is the front-end thesis in the software report, for one platform. The account, the license and the rails are Robinhood's, and they're what it is worth paying for. The interface, which decides what the customer sees, belongs on the customer's side. This app is one such front end: the brokerage's records read through Plaid, and the analysis done on the device. It tracks wash sales across every account, and it shows the managed account against the index and the trading account against the factors, none of which the broker's app does.

## The balance sheet of a dealer

At September 30, 2026, Robinhood had $58.3bn of assets on $10.1bn of equity, nearly six to one. Most of the assets are customers': segregated cash, securities borrowed and the margin loans the customers owe. Against them are payables to those same customers. The equity is the cushion under a balance sheet that grows with the customers' money, as a dealer's or a bank's does. This is Calomiris and Haber's bargain in small. The firm earns a spread on other people's money under rules the state sets (net capital, segregation of customer funds), and it is most exposed when the customers all want their money at once, as in January 2021, when the clearinghouse's collateral call forced it to restrict trading.

## What the market pays, and what fits

On December 4, 2026, Robinhood was worth $62bn: 6.2 times its book value, on a return on equity of 21% over the last four quarters. Against the valuation models here, scored on its own 63 month-ends since it listed:

| Model | Typical error | Model over market, all months | Over the last year |
| --- | --- | --- | --- |
| Fitted, with R&D | ×1.74 | 0.90 | 0.54 |
| Fitted | ×1.82 | 0.93 | 0.55 |
| Fitted, earnings and cash flow | ×1.84 | 0.97 | 0.52 |
| Industry P/E | ×1.88 | 0.50 | 0.60 |
| Industry P/B | ×2.12 | 1.02 | 0.40 |
| Ohlson | ×7.11 | 0.14 | 0.14 |

No model fits it well: the best is off by three quarters, typically. Over its life the fitted models valued it close to its market on average, but only because 2022 and 2023, when they put it at 1.5 to 1.9 times its market value, offset the years since, when they put it at half. Over the last year every model put it at half its market value or less. The market is paying for growth the statements don't yet show: customers' assets compounding at nearly 20% a year, new lines such as prediction markets, banking and the card, and earnings that a broker of this size could reach. Or it is pricing the trading cycle at its height, as it did in 2021.

## What would show which

- [ ] **Net deposits:** they hold above 15% of platform assets a year through a quarter in which markets fall
- [ ] **The mix:** transaction revenue stays above half of revenue without crypto's help; prediction markets survive the regulators (the CFTC and the states)
- [ ] **Order flow:** the SEC's order-competition proposal stays shelved, or the payment shrinks without revenue following
- [ ] **Credit:** provisions grow no faster than the margin book and the card's loans

As with every report here: this was written by Claude. Robinhood is the owner's main broker, and the report recommends no position.

## Sources

- Robinhood's statements: this repository's store (EDGAR filings, market values), to 2026-12-04
- [Robinhood Reports Third Quarter 2026 Results, 8-K exhibit 99.1](https://www.sec.gov/Archives/edgar/data/0001783879/000178387926000170/q32026robinhoodamendedex991.htm)
- Charles Ellis, *The Partnership: The Making of Goldman Sachs* (2008), for Marcus Goldman's notes
- Charles Calomiris and Stephen Haber, *Fragile by Design* (2014)

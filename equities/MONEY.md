# Money

Notes from 2026-11-29, for the app's Money screen (optimates
`Money.swift`), which comes before π and r: inflation and interest rates
are about money's price and its quantity, so money itself comes first.
The data:

- **FRED** (`fred/macro.txt`, monthly unless noted): the monetary base
  (`BOGMBASE`), currency (`CURRCIR`), reserves (`WRESBAL`, `TOTRESNS`), M1
  and M2 (`M1SL`, `M2SL`) and their velocities (`M1V`, `M2V`, quarterly),
  the Fed's balance sheet (`WALCL`), the rate on reserves (`IOER` to 2021,
  `IORB` since) and overnight reverse repurchases (`RRPONTSYD`).
- **Jordà, Schularick and Taylor's macrohistory database**, 18 countries
  since 1870 (`load-housing`): broad money (`JST_MONEY_<ISO>`), narrow
  money (`JST_NARROWM_`, about the monetary base for the US), nominal GDP,
  prices, the short rate, and whether the exchange rate was fixed
  (`JST_PEG_`: the gold standard, Bretton Woods).

## What money is

Money is what is generally accepted in payment: the medium of exchange,
and so also the unit prices are quoted in and a store of value. In the
US today it comes in layers, each a liability of someone:

| | What it is | Whose liability | October 2026 |
|---|---|---|---|
| **The monetary base** (M0) | currency, and banks' reserves at the Fed | the Fed's | $5.5tn |
| **M1** | currency held by the public, checking deposits, and since May 2020 savings deposits | the Fed's and banks' | $20.2tn |
| **M2** | M1, small time deposits, retail money market funds | banks' and funds' | $23.5tn |

M1 jumped in May 2020 when the Fed redefined it to include savings
deposits, which banks could by then use like checking: a break in the
series, not a flood of money. M3 (large time deposits, institutional money
funds, repurchase agreements) was discontinued in 2006.

## Florence: the florin, the bill and the books

Before metal was a theory, it was a coin, and much of what finance is
still made of came out of Renaissance Italy, Florence above all.

**Wool and silk.** Florence grew rich on cloth.
- **The Calimala guild** bought rough cloth from Flanders and France, then dyed and finished it for the luxury market.
- **The Arte della Lana**, the wool guild, wove its own from English and Spanish wool. By the early 1300s it employed perhaps a third of the city.
- **Silk (the Arte di Por Santa Maria)** took over in the 1400s, when wool declined.

Trade at that distance needed three things: a coin buyers trusted, a way to pay in Bruges or London without shipping coin, and accounts that a partnership of absent partners could trust.

**The florin (1252).** Florence struck a gold coin of about 3.5 grams of nearly pure gold, and kept it so for centuries. It became Europe's unit of account in large trade, and Venice's ducat (1284) copied it. A reliable coin is what Gresham's law protects: good money is driven out only when bad money is let in.

**The bill of exchange (lettera di cambio).**
- **Four parties.** A merchant in Florence paid florins to a banker. The banker wrote to his correspondent in Bruges, ordering him to pay a named person the equivalent in local money after a set time (the usance, a month or more).
- **What it bundled:**
  - **Payment without carrying coin**, so the money crossed Europe on paper.
  - **A currency exchange.**
  - **Credit for the time between.** The exchange rate was set so that the round trip earned more than it cost, which made it interest in all but name.
- **Usury.** The Church forbade interest on a loan, but not profit on an exchange whose rate might move against the lender. The bill's interest was legitimate because it carried that risk. Raymond de Roover (*The Rise and Decline of the Medici Bank*, 1963) showed that banking in this period was mostly dealing in exchange. Where no goods moved at all, the "dry exchange" (cambio secco) was a loan disguised as an exchange, and preachers condemned it.
- **What it became.** The bill was endorsed and traded from the 1500s and discounted from the 1600s. It became the commercial paper and bankers' acceptances that money markets still run on.

**Double-entry bookkeeping.**
- **The method.** Every transaction is written twice, a debit to one account and an equal credit to another, so the books always balance. What the partners put in and what the firm earned, its capital and profit, falls out as the balance.
- **The earliest books:**
  - the Florentine firm of Rinieri Fini and Giovanni Farolfi kept books in this way in 1299–1300;
  - Genoa's treasury officials (the massari) kept them in 1340;
  - Francesco Datini of Prato, whose archive survives whole (1380s–1410), ran a network of partnerships on them.
- **Pacioli (1494).** Luca Pacioli, a friar and a friend of Leonardo, printed the first description in his *Summa de arithmetica* (Venice), as "the method of Venice". It came three centuries after Fibonacci's *Liber Abaci* (Pisa, 1202) brought Hindu-Arabic numerals to Italy's merchants, with problems in partnership shares, exchange and interest that are early present-value arithmetic (William Goetzmann, *Money Changes Everything*, 2016).
- **What it made possible.** Double entry separated the firm from its owners. The Medici bank (1397–1494) was a set of partnerships, one for each branch, in Rome, Venice, Geneva, Bruges, London and Avignon, with the Florentine parent holding a share of each. Each branch's books showed its capital and profit. That is the holding company, and it is what a balance sheet in this app still is: assets, liabilities, and equity as what's left.
- **How much it mattered.** Werner Sombart claimed that capitalism could not have been thought without double entry. Basil Yamey answered that merchants made their decisions without it, and the argument is still open.

**Public debt: the Monte.**
- **Florence.** In 1345 it consolidated its forced loans into one fund, the Monte Comune. Citizens' shares paid interest and could be sold, which made it one of the first markets in government debt. The Monte delle doti (1425) invested a father's deposit until his daughter married, and the dowry it paid funded the state meanwhile.
- **Elsewhere.** Venice had its prestiti, and Genoa's creditors ran the Casa di San Giorgio (1407) and, through it, much of the state.

**States and banks.**
- **Lending to kings.** Florence's great banks lent to kings: the Bardi and Peruzzi to Edward III of England, for his war with France. When he stopped paying in the 1340s, they failed (1343–46). The Medici were the papacy's bankers, and they became Florence's rulers.
- **Calomiris and Haber.** Charles Calomiris and Stephen Haber (*Fragile by Design: The Political Origins of Banking Crises and Scarce Credit*, 2014) argue that this is the rule and not an accident. States and banks coevolve:
  - **What each needs from the other.** A state needs banks to finance it. Banks need the state's charter, its courts and often its protection.
  - **The "game of bank bargains".** A banking system is whatever deal the state, the bankers and the coalitions the state depends on can strike. Its stability, and who gets credit, follow from the bargain, not from economics alone.
  - **Their cases:**
    - England's Bank of England (1694), chartered to lend to William III;
    - the US's fragile unit banks, a populist bargain, against Canada's few branch banks, which have had no crises;
    - Mexico and Brazil under autocrats.
- **What it means for this screen.** Florence's bankers, financing popes and kings with bills and buying a share in the state's debt, were the first round of that game. The central banks and reserves charted above are its latest.

**Sources:** Raymond de Roover, *The Rise and Decline of the Medici Bank, 1397–1494* (1963); Richard Goldthwaite, *The Economy of Renaissance Florence* (2009); Luca Pacioli, *Summa de arithmetica, geometria, proportioni et proportionalità* (1494); Basil Yamey, "Scientific Bookkeeping and the Rise of Capitalism", Economic History Review (1949); William Goetzmann, *Money Changes Everything* (2016); Charles Calomiris and Stephen Haber, *Fragile by Design* (2014).

## From metal to the interest rate

**Mercantilism** (Thomas Mun, *England's Treasure by Forraign Trade*,
1664) took a nation's wealth to be its gold and silver, gained by
exporting more than it imported. **Hume** answered it in 1752 ("Of the
Balance of Trade"): the price-specie flow. Gold flowing in raises prices
at home, which cuts exports and raises imports until it flows out again.
The quantity of money settles itself, and only prices depend on it. Adam
Smith (1776) put wealth in what money buys.

**The metallic standards.** The US began on two metals: the Coinage Act
of 1792 set silver at 15 times gold's weight to the dollar, and as the
market ratio moved one metal or the other left circulation (Gresham's
law). The Coinage Act of 1873 dropped the silver dollar, "the Crime of
'73" to the silver interests. Debtors and farmers wanted silver's
inflation (Bryan's "Cross of Gold", 1896), and the Gold Standard Act of
1900 ended the argument. Under the classical gold standard (about
1879–1914) the money stock was bound to gold, and prices fell for two
decades when gold was scarce (1873–1896) and rose after the strikes in
South Africa and the Klondike.

**The quantity theory**, Irving Fisher's *The Purchasing Power of Money*
(1911): $`MV = PY`$, money times its velocity is spending. With velocity
and output given, prices move with money. The view of money as a stock,
set by gold or by the central bank, and of prices as following it.

**Wicksell's turn** (*Interest and Prices*, 1898): a modern credit
economy has no fixed stock of money. Banks lend and so create deposits;
what governs spending is the bank rate against the natural rate of
interest, the return on capital. A rate below the natural rate makes a
cumulative expansion of credit and prices; above it, a contraction. This
is the economy of today's central banks, which set a short interest rate
and supply whatever money the economy demands at it: money is
**endogenous**. Keynes's liquidity preference (1936) and Woodford's
*Interest and Prices* (2003), which models a "cashless" economy where
money appears only as the rate the central bank sets, finish the turn.
William Poole (1970) showed when each target is better: a rate when the
demand for money is unstable, a money stock when spending is.

The exchange-rate regimes since: the gold exchange standard of the 1920s;
its collapse in the 1930s; **Bretton Woods** (1944), the dollar convertible
into gold at $35 an ounce and other currencies pegged to the dollar; and
since Nixon closed the gold window (August 15, 1971), fiat money.

## The Great Depression

**Friedman and Schwartz** (*A Monetary History of the United States,
1867–1960*, 1963), "The Great Contraction": the money stock fell by
about a third from 1929 to 1933, as a third of the banks failed and the
public and the surviving banks hoarded cash. The Fed, created in 1913 to
be the lender of last resort, let it happen. The base actually rose; the
money built on it collapsed. In the macrohistory data:

| US, 1929–1933 | |
|---|---|
| Broad money | −25% ($55bn to $42bn) |
| Narrow money (about the base) | +20% |
| Prices | −24% |
| Nominal GDP | −45% |

Their reading made the Depression a monetary failure, and what Friedman
took from it was a rule: grow the money stock at a constant rate (the
k-percent rule), and "inflation is always and everywhere a monetary
phenomenon".

**Bernanke** added two things. The credit channel ("Nonmonetary Effects
of the Financial Crisis in the Propagation of the Great Depression",
1983): bank failures destroyed the knowledge of borrowers that only banks
had, so credit stopped even for sound borrowers, a cost beyond the fall
in money. And the gold standard as the transmitter ("The Macroeconomics
of the Great Depression: A Comparative Approach", 1995, following
Eichengreen and Sachs, 1985, and Eichengreen's *Golden Fetters*, 1992):
countries tied to gold had to deflate together, and the sooner a country
left gold the sooner it recovered. The US recovered from March 1933, when
Roosevelt suspended gold and then devalued the dollar ($20.67 an ounce
to $35, 1934); prices rose despite the largest output gap in its history.
At Friedman's ninetieth birthday in 2002, Bernanke, then a Fed governor:
"Regarding the Great Depression. You're right, we did it. We're very
sorry. But thanks to you, we won't do it again."

## Monetarism, and its fading

Volcker's Fed targeted reserves from October 1979 to break inflation,
and did, with the deepest recession since the 1930s. But the relation the
quantity theory needs, a stable velocity, broke in the 1980s: deregulated
deposits paid interest, and money's demand moved with rates. The Fed
stopped targeting M1 in 1987, and Greenspan told Congress in 1993 that M2
had been "downgraded" as an indicator. Velocity has drifted far since
(M2's from about 2.2 in 1997 to 1.1 in 2020).

**DeLong** ("The Triumph of Monetarism?", 2000) argued that monetarism
won by being absorbed: that money and the central bank, not fiscal
policy, steer demand; that there is no lasting trade-off between
inflation and unemployment; and that rules beat discretion, all became
the mainstream New Keynesian view, while money growth targets themselves
were dropped.

## Since 2008

The Fed bought Treasuries and mortgage bonds by the trillion
(quantitative easing) and began paying interest on reserves (October
2008). The base rose 4.6 times from 2007 to 2014, while broad money rose
56% and prices 14%: as in the 1930s, money built on the base didn't follow
it. Paying interest on reserves (`IOER`, then `IORB`) made a floor
system: with reserves abundant, the rate paid on them is the policy
rate, and the quantity of reserves no longer sets it.

**Krugman** ("It's Baaack: Japan's Slump and the Return of the Liquidity
Trap", 1998): at a zero short rate money and short-term bonds are perfect
substitutes, so buying one with the other does nothing, unless the central
bank can "credibly promise to be irresponsible", to let inflation run
later. From 2008 he argued for fiscal stimulus, and that quantitative
easing alone would do little, as the base's growth without prices bore
out; DeLong (with Summers, "Fiscal Policy in a Depressed Economy", 2012)
argued the same, that at the zero bound fiscal expansion can pay for
itself.

**Rognlie** ("Money is debt", 2011), from Sargent: "the Fed is like a
portfolio manager who manages a portfolio made up wholly of debts", the
government's, choosing how much is money and how much bills or bonds, but
not the total. Once reserves pay interest about equal to the bill rate,
money is just another government debt: a "helicopter drop" of new money
is a transfer financed by debt, fiscal policy with its usual costs,
unless it changes what people expect the Fed to do later.

**Sumner** (market monetarism; "Simple models and simple-minded
reasoning", 2011) answers both from the other side. Interest rates don't
measure the stance of monetary policy (low rates in 1930–33 and 2008–09
came with money that was tight); nominal GDP does. NGDP growth above 5%
(the 1970s) is money too easy, NGDP falling (the 1930s, late 2008) money
too tight, steady 5% the Great Moderation. Policy works through expected
future NGDP (the "hot potato" of money nobody wants to hold), so a
central bank that targets the level of NGDP is never out of ammunition.
His quarrel with the toy models: they make output depend on the real
interest rate, which he sees as the wrong variable.

**2020–2023** brought the quantities back: M2 grew 41% from February 2020
to March 2022, the fastest since the 1940s, and inflation followed in
2021–22; then M2 fell 5% to October 2023, its first fall in the FRED
series (from 1959). Whether the money caused the inflation, or the
spending that created both did, is the old argument again.

## What the screen shows

- The layers of money, and their growth.
- Velocity: spending per dollar of money, and how far it has moved.
- Money against spending: M2's growth beside nominal GDP's (Sumner's
  measure of the stance).
- The Fed's balance sheet and the floor: reserves, reverse repurchases,
  the rate on reserves and the fed funds rate.
- Since 1870 (the macrohistory data): broad money over GDP (velocity's
  inverse), the money multiplier (broad over narrow money), and money
  growth beside inflation, with the gold standard and Bretton Woods years
  marked.

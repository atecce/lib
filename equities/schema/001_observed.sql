-- The store, as observed: what the sources gave, nothing derived from it
-- (quarters from year-to-date totals, valuations, the first or latest of a
-- value's reports, currencies: equities computes those when asked). One
-- text for both databases, Postgres on the server and SQLite on the devices,
-- in the SQL they share: plain types (text, integer, bigint, double
-- precision, date), keys and checks inline, timestamps as ISO 8601 text
-- written by the store, ids assigned by the store (no sequences).

-- A company that files: with the SEC (CIK), Japan's FSA (EDINET code) or
-- Taiwan's exchange (MOPS code).
CREATE TABLE issuer (
    id          integer PRIMARY KEY,
    name        text NOT NULL,
    cik         bigint UNIQUE,
    edinet_code text UNIQUE,
    mops_code   text UNIQUE,
    sic         text
);
CREATE INDEX issuer_sic_idx ON issuer (sic);

-- A ticker: where the shares trade, in what currency.
CREATE TABLE listing (
    ticker     text PRIMARY KEY,
    issuer_id  integer NOT NULL REFERENCES issuer (id),
    exchange   text,
    currency   text NOT NULL CHECK (length(currency) = 3),
    written_at text
);
CREATE INDEX listing_issuer_id_idx ON listing (issuer_id);

-- Shares per traded unit, from a date (an ADR's ratio).
CREATE TABLE depositary_ratio (
    ticker          text NOT NULL REFERENCES listing (ticker),
    from_date       date NOT NULL,
    shares_per_unit double precision NOT NULL,
    PRIMARY KEY (ticker, from_date)
);

-- A report as filed: EDGAR's 10-K, 10-Q, 20-F; EDINET's; MOPS'.
CREATE TABLE filing (
    accession  text PRIMARY KEY,
    issuer_id  integer NOT NULL REFERENCES issuer (id),
    source     text NOT NULL CHECK (source IN ('edgar', 'edinet', 'mops')),
    form       text NOT NULL,
    period_end date,
    filed_at   date NOT NULL
);
CREATE INDEX filing_issuer_id_filed_at_idx ON filing (issuer_id, filed_at);

-- A value as one filing reported it. The same value (issuer, item,
-- period, period end, currency) can come in several filings: the original
-- and its restatements.
CREATE TABLE fact (
    issuer_id  integer NOT NULL REFERENCES issuer (id),
    item       text NOT NULL,
    period     text NOT NULL CHECK (period IN ('pit', '3m', '6m', '9m', '12m')),
    period_end date NOT NULL,
    currency   text NOT NULL CHECK (length(currency) = 3),
    value      double precision NOT NULL,
    accession  text NOT NULL REFERENCES filing (accession),
    PRIMARY KEY (issuer_id, item, period, period_end, currency, accession)
);
CREATE INDEX fact_accession_idx ON fact (accession);

-- Daily prices of a listing as traded, with what it takes to adjust them.
CREATE TABLE price (
    ticker       text NOT NULL REFERENCES listing (ticker),
    date         date NOT NULL,
    close        double precision NOT NULL,
    adj_close    double precision,
    split_factor double precision NOT NULL DEFAULT 1,
    dividend     double precision NOT NULL DEFAULT 0,
    PRIMARY KEY (ticker, date)
);

-- FRED's series and their observations.
CREATE TABLE fred_series (
    id           text PRIMARY KEY,
    title        text,
    first_date   date,
    last_date    date,
    observations integer NOT NULL DEFAULT 0,
    loaded_at    text NOT NULL
);
CREATE TABLE fred_observation (
    series_id text NOT NULL REFERENCES fred_series (id),
    date      date NOT NULL,
    value     double precision,
    PRIMARY KEY (series_id, date)
);

-- Stooq's symbols and their month-end prices, adjusted for splits and
-- dividends.
CREATE TABLE stooq_symbol (
    symbol     text PRIMARY KEY,
    grp        text NOT NULL,
    first_date date NOT NULL,
    last_date  date NOT NULL,
    cik        bigint
);
CREATE INDEX stooq_symbol_cik_idx ON stooq_symbol (cik);
CREATE TABLE stooq_month (
    symbol text NOT NULL,
    date   date NOT NULL,
    close  double precision NOT NULL,
    volume double precision NOT NULL,
    PRIMARY KEY (symbol, date)
);

-- Funds' reports (N-PORT), their holdings, and their share classes.
CREATE TABLE fund_report (
    accession   text PRIMARY KEY,
    series_id   text NOT NULL,
    report_date date NOT NULL,
    net_assets  double precision NOT NULL,
    UNIQUE (series_id, report_date)
);
CREATE TABLE fund_holding (
    accession      text NOT NULL REFERENCES fund_report (accession) ON DELETE CASCADE,
    "position"     integer NOT NULL,
    issuer         text NOT NULL,
    title          text,
    cusip          text,
    isin           text,
    ticker         text,
    value_usd      double precision NOT NULL,
    percent        double precision NOT NULL,
    asset_category text,
    issuer_type    text,
    country        text,
    maturity       date,
    coupon_type    text,
    coupon         double precision,
    PRIMARY KEY (accession, "position")
);
CREATE INDEX fund_holding_isin_idx ON fund_holding (isin);
CREATE INDEX fund_holding_ticker_idx ON fund_holding (ticker);
CREATE TABLE fund_class (
    ticker    text PRIMARY KEY,
    cik       bigint NOT NULL,
    series_id text NOT NULL,
    class_id  text NOT NULL
);
CREATE INDEX fund_class_series_idx ON fund_class (series_id);

-- ISINs to tickers (OpenFIGI).
CREATE TABLE security_isin (
    isin          text PRIMARY KEY,
    ticker        text NOT NULL,
    name          text,
    security_type text
);
CREATE INDEX security_isin_ticker_idx ON security_isin (ticker);

-- The portfolio, through Plaid: accounts, securities, holdings by day,
-- transactions, and when each institution was last synced.
CREATE TABLE portfolio_account (
    account_id  text PRIMARY KEY,
    item_id     text NOT NULL,
    institution text,
    name        text NOT NULL,
    type        text,
    subtype     text,
    balance     double precision,
    updated_at  text NOT NULL
);
CREATE TABLE portfolio_security (
    security_id text PRIMARY KEY,
    ticker      text,
    name        text,
    type        text,
    subtype     text,
    option_type text,
    strike      double precision,
    expiration  date,
    underlying  text
);
CREATE TABLE portfolio_holding (
    as_of       date NOT NULL,
    account_id  text NOT NULL REFERENCES portfolio_account (account_id),
    security_id text NOT NULL REFERENCES portfolio_security (security_id),
    quantity    double precision NOT NULL,
    price       double precision,
    value       double precision,
    cost_basis  double precision,
    price_as_of date,
    PRIMARY KEY (as_of, account_id, security_id)
);
CREATE TABLE portfolio_transaction (
    transaction_id text PRIMARY KEY,
    account_id     text NOT NULL REFERENCES portfolio_account (account_id),
    security_id    text REFERENCES portfolio_security (security_id),
    date           date NOT NULL,
    type           text,
    subtype        text,
    quantity       double precision,
    price          double precision,
    amount         double precision,
    fees           double precision,
    name           text
);
CREATE INDEX portfolio_transaction_security ON portfolio_transaction (account_id, security_id, date);
CREATE TABLE portfolio_sync (
    item_id   text PRIMARY KEY,
    synced_at text NOT NULL
);

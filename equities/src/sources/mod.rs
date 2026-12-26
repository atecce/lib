//! The sources, as pure logic: what to ask each for and how to read its
//! replies. The asking itself is the caller's, through [`Http`]: the server
//! and the nightly jobs implement it with reqwest, the apps with URLSession
//! (through uniffi), so every client reads the sources with the same code.
//! An app that can't reach api.atec.pub fetches from the sources directly.

pub mod edgar;
pub mod edinet;
pub mod french;
pub mod mops;
pub mod sp500;
pub mod stooq;
pub mod fred;
pub mod tiingo;
pub mod yahoo;
/// A company's news: Yahoo's headlines and its filings, as one list.
pub mod news;
pub mod sustainability;
/// Remaining performance obligations: the backlog, and its named customers.
pub mod backlog;
mod backlog_filed;
/// What results releases state that XBRL doesn't: power, run-rates, AI revenue.
pub mod releases;
mod releases_filed;
/// The commitments companies announce in their 8-Ks.
pub mod agreements;
pub mod maturities;
mod maturities_filed;
pub mod model_sales;
mod model_sales_filed;
mod agreements_filed;
/// Gross interest expense as filed in the companies' XBRL facts.
pub mod interest;
mod interest_filed;
/// Every company lib knows, and its CIK (src/universe.txt).
pub mod universe;
/// Total revenue as filed in the companies' XBRL facts.
pub mod revenue;
mod revenue_filed;
pub mod grid;
mod grid_years;
mod grid_sites_eia;
pub mod utilities;
mod utility_sales;
mod utility_eia861;

/// One HTTP header.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Header {
    pub name: String,
    pub value: String,
}

/// A reply: its status and body.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct HttpReply {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Why a request had no reply.
#[derive(Debug, uniffi::Error)]
pub enum HttpError {
    /// The network, DNS, TLS, a timeout: no reply at all.
    Transport { message: String },
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self { HttpError::Transport { message } => write!(f, "{}", message) }
    }
}

impl std::error::Error for HttpError {}

impl From<uniffi::UnexpectedUniFFICallbackError> for HttpError {
    fn from(e: uniffi::UnexpectedUniFFICallbackError) -> Self {
        HttpError::Transport { message: e.reason }
    }
}

/// GET, implemented by the caller, following redirects: async, so an app
/// answers with its own async networking (URLSession's), no thread of its
/// waiting; a server or a tool may do its blocking I/O inside.
#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait Http: Send + Sync {
    async fn get(&self, url: String, headers: Vec<Header>) -> Result<HttpReply, HttpError>;
}

/// `http.get`, waited for on the calling thread: for the syncs, which run
/// on threads of their own (an app's store runs them so), never an app's.
pub fn get_blocking(http: &dyn Http, url: String, headers: Vec<Header>) -> Result<HttpReply, HttpError> {
    futures::executor::block_on(http.get(url, headers))
}

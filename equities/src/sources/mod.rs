//! The sources, as pure logic: what to ask each for and how to read its
//! replies. The asking itself is the caller's, through [`Http`]: the server
//! and the nightly jobs implement it with reqwest, the apps with URLSession
//! (through uniffi), so every client reads the sources with the same code.
//! An app that can't reach api.atec.pub fetches from the sources directly.

pub mod edgar;
pub mod edinet;
pub mod french;
pub mod mops;
pub mod fred;
pub mod tiingo;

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

/// GET, implemented by the caller: blocking (the apps call into Rust off
/// the main thread), following redirects.
#[uniffi::export(with_foreign)]
pub trait Http: Send + Sync {
    fn get(&self, url: String, headers: Vec<Header>) -> Result<HttpReply, HttpError>;
}

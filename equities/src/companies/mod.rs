//! The companies studied in depth, each a module of its own beside its
//! README (its history, read from its filings): its statements as it
//! presents them, implementing equities' generic traits, and the elements,
//! names and corrections that are claims about it rather than about a
//! source. `crate::company` finds them by issuer.

pub mod aapl;
pub mod brk;
pub mod gs;
pub mod hood;
pub mod amd;
pub mod avgo;
pub mod crwv;
pub mod intu;
pub mod iren;
pub mod mu;
pub mod sndk;
pub mod twlo;
pub mod jpm;
pub mod net;
pub mod okta;
pub mod nvda;
pub mod smfg;
pub mod tsm;
pub mod tsla;
// Companies with only their own elements so far (company.rs).
pub mod f;
pub mod gm;
pub mod hmc;
pub mod intc;
pub mod tm;

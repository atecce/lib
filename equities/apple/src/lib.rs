//! The apps' library: equities (and, as they come, the stores the devices
//! keep) as one static library for uniffi. It exports nothing of its own;
//! equities' exports come with it.

uniffi::setup_scaffolding!();

pub use equities;

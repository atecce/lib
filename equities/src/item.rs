//! The items and the values reported for them: accounts' (accounts::item),
//! here at their old path.

pub use accounts::item::*;

#[cfg(test)]
mod tests {
    use super::*;

    /// perl/Items.pm is the macro's.
    #[test]
    fn perls_copy_is_current() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/perl/Items.pm");
        assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), perl_module(),
                   "regenerate: cargo run -p equities --example items_pm > equities/perl/Items.pm");
    }
}

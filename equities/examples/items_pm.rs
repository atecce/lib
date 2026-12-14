//! Writes perl/Items.pm, Perl's copy of the items' labels:
//!     cargo run -p equities --example items_pm > equities/perl/Items.pm
fn main() {
    print!("{}", equities::item::perl_module());
}

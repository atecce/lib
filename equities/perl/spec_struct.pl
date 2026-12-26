#!/usr/bin/perl
# spec_struct.pl SPEC...: each spec's struct as Rust (Statement.pm's
# definition): its doc comments and derives, the filing's date and period
# ("period p": a flow's), then a field per spec field in the spec's order,
# f64, or Option<f64> where the field ends in "?". Whether or not the spec
# says "define yes" (with which literals.pl writes it into the generated
# file): a new spec's struct, to read before it does.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Statement;

for my $path (@ARGV) {
    my $s = Statement::spec($path);
    $s->{struct} or die "$path: no struct\n";
    print Statement::definition($s), "\n";
}

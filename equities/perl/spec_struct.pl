#!/usr/bin/perl
# spec_struct.pl SPEC...: each spec's struct as Rust (Statement.pm's
# format): its name, the filing's date and period ("period p": a flow's),
# then a field per spec field in the spec's order, f64, or Option<f64>
# where the field ends in "?". What a new company's statements.rs starts
# from, beside literals.pl's filed.rs of the same specs; the doc comments
# are for a person to write.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Statement;

for my $path (@ARGV) {
    my $s = Statement::spec($path);
    my $name = $s->{struct} or die "$path: no struct\n";
    print "#[derive(Clone, Copy, Debug, PartialEq)]\npub struct $name {\n    pub date: NaiveDate,\n";
    print "    pub $s->{period}: Period,\n" if $s->{period};
    for my $f (@{$s->{fields}}) {
        my $field = $f->[0];
        my $optional = $field =~ s/\?$//;
        print "    pub $field: ", ($optional ? 'Option<f64>' : 'f64'), ",\n";
    }
    print "}\n\n";
}

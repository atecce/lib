#!/usr/bin/perl
# elemental.pl [--since DAY] [--struct] CACHE/CIK STATEMENT...: a company's
# statements from its 10-Qs' and 10-Ks' report pages, by XBRL element
# (Elemental.pm): what literals.pl writes from specs, without them. Each
# STATEMENT is "REPORT-REGEX|STRUCT|FN|FLOW", FLOW "quarter" (a 10-Q's
# three months, a 10-K's twelve: the income statement), "prior" (the same,
# the year before's column, as the filing presents it: a recast), "ytd" (the year to
# date: the cash flows) or "pit" (the balance sheet). Each field is an
# element's, named by its item of lib's or else by the element; an Option
# where a filing lacks it. Writes the company's filed.rs (a header, then
# each statement's function of literals), or with --struct each struct
# and its impl_reported! (statements.rs's start). Warnings to standard
# error.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Elemental;

my ($since, $struct_only) = ('', 0);
while (@ARGV && $ARGV[0] =~ /^--/) {
    my $o = shift;
    if ($o eq '--since') { $since = shift } elsif ($o eq '--struct') { $struct_only = 1 } else { die "unknown option $o\n" }
}
my ($dir, @statements) = @ARGV;
die "usage: elemental.pl [--since DAY] [--struct] CACHE/CIK REPORT-REGEX|STRUCT|FN|FLOW...\n" unless @statements;
# The last three parts from the right: the report's regex may hold a "|".
my @parsed = map {
    my @p = /^(.*)\|([A-Z]\w*)\|([a-z_]+)\|(quarter|prior|ytd|pit)$/ or die "not REPORT-REGEX|STRUCT|FN|FLOW: $_\n";
    \@p;
} @statements;

# The whole file: its structs (each field an element's: the item it is,
# else the element), their items (impl_reported!), then their literals; a
# new item, or a filing with a new line, regenerates both together.
unless ($struct_only) {
    print "//! Every 10-Q's and 10-K's statements as filed, oldest first, read by\n"
        . "//! their XBRL elements from the filings' report pages by lib's\n"
        . "//! perl/elemental.pl: each statement's struct (a field per element,\n"
        . "//! named by the item of lib's it is, else by the element; a member's\n"
        . "//! line by the element and the member; an Option where a filing lacks\n"
        . "//! it), its items, and each filing's. Generated: regenerate rather\n"
        . "//! than edit.\n\n"
        . "use chrono::NaiveDate;\n\nuse crate::Period;\n";
}
my @read = map {
    my ($want, $struct, $fn, $flow) = @$_;
    my $s = Elemental::statement($dir, $want, $since, $flow);
    warn "$struct: $_\n" for @{$s->{warnings}};
    die "$struct: no statements\n" unless @{$s->{statements}};
    [$s, $struct, $fn, $flow];
} @parsed;
for my $r (@read) {
    print "\n", Elemental::rust_struct($r->[0], $r->[1], $r->[3]);
}
unless ($struct_only) {
    print "\n", Elemental::rust_literals(@$_) for @read;
}

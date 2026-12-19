#!/usr/bin/perl
# elemental.pl [--since DAY] [--struct] CACHE/CIK STATEMENT...: a company's
# statements from its 10-Qs' and 10-Ks' report pages, by XBRL element
# (Elemental.pm): what literals.pl writes from specs, without them. Each
# STATEMENT is "REPORT-REGEX|STRUCT|FN|FLOW", FLOW "quarter" (a 10-Q's
# three months, a 10-K's twelve: the income statement), "ytd" (the year to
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
    my @p = /^(.*)\|([A-Z]\w*)\|([a-z_]+)\|(quarter|ytd|pit)$/ or die "not REPORT-REGEX|STRUCT|FN|FLOW: $_\n";
    \@p;
} @statements;

unless ($struct_only) {
    print "//! Every 10-Q's and 10-K's statements as filed, oldest first, read by\n"
        . "//! their XBRL elements from the filings' report pages by lib's\n"
        . "//! perl/elemental.pl. Generated: regenerate rather than edit.\n\n"
        . "use super::{" . join(', ', map { $_->[1] } @parsed) . "};\n\n";
}
my $first = 1;
for my $p (@parsed) {
    my ($want, $struct, $fn, $flow) = @$p;
    my $s = Elemental::statement($dir, $want, $since, $flow);
    warn "$struct: $_\n" for @{$s->{warnings}};
    die "$struct: no statements\n" unless @{$s->{statements}};
    print "\n" unless $first;
    $first = 0;
    print $struct_only ? Elemental::rust_struct($s, $struct, $flow) : Elemental::rust_literals($s, $struct, $fn, $flow);
}

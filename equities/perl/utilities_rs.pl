#!/usr/bin/perl
# utilities_rs.pl [CSV...]: utilities' electricity sales by class (GWh), a
# year at a time, from their parents' 10-Ks (exelon_deliveries.pl's and
# bhe_sales.pl's CSVs: utility,year,class,GWh; by default
# ~/optimates/data/utilities/*.csv) as Rust, for src/sources/utility_sales.rs.
# Utilities with fewer than three years are left out (Exelon stopped its
# decoupled utilities' tables).
use strict;
use warnings;

my @files = @ARGV ? @ARGV : glob "$ENV{HOME}/optimates/data/utilities/*.csv";
my (%rows, %years);
for my $f (@files) {
    open my $in, '<', $f or die "$f: $!\n";
    <$in>;
    while (<$in>) {
        chomp;
        my ($u, $y, $c, $v) = /^([^,]+),(\d{4}),("[^"]*"|[^,]*),([\d.]+)$/ or next;
        $c =~ s/"//g;
        push @{$rows{$u}}, [$y, $c, $v];
        $years{$u}{$y}++;
    }
}
print <<'RS';
//! Utilities' electricity sales by customer class (GWh), a year at a time,
//! from their parents' 10-Ks: Exelon's (perl/exelon_deliveries.pl) and
//! Berkshire Hathaway Energy's (perl/bhe_sales.pl). Generated: regenerate
//! rather than edit (perl/utilities_rs.pl).

/// A utility's year of one class's sales.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sales {
    pub utility: &'static str,
    pub year: i32,
    /// As its 10-K names it: "Residential", "Large commercial & industrial",
    /// "Total retail".
    pub class: &'static str,
    pub gwh: f64,
}

/// Every utility's, by utility, oldest first.
pub static SALES: &[Sales] = &[
RS
my $n = 0;
for my $u (sort keys %rows) {
    next if keys %{$years{$u}} < 3;
    for (sort { $a->[0] <=> $b->[0] || $a->[1] cmp $b->[1] } @{$rows{$u}}) {
        printf "    Sales { utility: \"%s\", year: %d, class: \"%s\", gwh: %s_f64 },\n", $u, @$_;
        $n++;
    }
}
print "];\n";
print STDERR "$n rows\n";

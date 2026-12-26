#!/usr/bin/perl
# grid_rs.pl [DIR]: the EIA-930 hourly files eia930.pl wrote (DIR, by
# default ~/optimates/data/eia930: "PJM-PE.csv" a zone, "ERCO.csv" a
# balancing authority) summed a year at a time, as Rust, for
# src/sources/grid_years.rs: each year's energy, average and peak, the
# hours read, and the hours dropped as impossible (over ten times the
# zone's median, or below zero). Only whole-ish years: a year with fewer
# than 1,000 hours is left out.
use strict;
use warnings;

my $dir = shift // "$ENV{HOME}/optimates/data/eia930";
my @rows;
for my $file (sort glob "$dir/*.csv") {
    (my $zone = $file) =~ s{.*/|\.csv$}{}g;
    $zone =~ s/-/:/;
    open my $in, '<', $file or die "$file: $!\n";
    my @h;
    while (<$in>) { chomp; my ($t, $v) = split /,/; push @h, [$t, $v] if defined $v && length $v }
    next unless @h;
    my @sorted = sort { $a <=> $b } map { $_->[1] } @h;
    my $median = $sorted[int(@sorted / 2)];
    my (%sum, %n, %peak, %dropped);
    for (@h) {
        my ($y) = $_->[0] =~ /^(\d{4})/;
        my $v = $_->[1];
        if ($v < 0 || $v > 10 * $median) { $dropped{$y}++; next }
        $sum{$y} += $v; $n{$y}++;
        $peak{$y} = $v if $v > ($peak{$y} // 0);
    }
    for my $y (sort keys %n) {
        next if $n{$y} < 1000;
        push @rows, sprintf '    Year { zone: "%s", year: %d, mwh: %.1f, avg_mw: %.1f, peak_mw: %.1f, hours: %d, dropped: %d },',
            $zone, $y, $sum{$y}, $sum{$y} / $n{$y}, $peak{$y}, $n{$y}, $dropped{$y} // 0;
    }
}
print <<'RS';
//! Each zone's demand a year at a time, summed from the EIA-930 hourly
//! files. Generated: regenerate rather than edit (perl/grid_rs.pl).

/// A zone's year (crate::sources::grid).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    pub zone: &'static str,
    pub year: i32,
    pub mwh: f64,
    pub avg_mw: f64,
    pub peak_mw: f64,
    pub hours: u32,
    pub dropped: u32,
}

/// Every zone's years, by zone, oldest first.
pub static YEARS: &[Year] = &[
RS
print "$_\n" for @rows;
print "];\n";
printf STDERR "%d zone-years\n", scalar @rows;

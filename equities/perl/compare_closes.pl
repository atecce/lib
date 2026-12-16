#!/usr/bin/perl
# compare_closes.pl TICKER REBUILT.csv: the rebuilt closes ("YYYY-MM-DD,
# close") against the store's actual closes (Tiingo's, read only to check:
# never shipped), by year: the days compared and the median and worst
# relative error.
use strict;
use warnings;

my ($ticker, $csv) = @ARGV;
die "usage: compare_closes.pl TICKER REBUILT.csv\n" unless defined $csv;
die "not a ticker: $ticker\n" unless $ticker =~ /^[A-Z.-]+$/;
my $url = $ENV{STORE_URL} // 'host=localhost dbname=financials';
my %actual;
open my $psql, '-|', 'psql', $url, '-At', '-F,', '-c', "SELECT date, close FROM price WHERE ticker = '$ticker'" or die "psql: $!\n";
while (my $line = <$psql>) { chomp $line; my ($d, $c) = split /,/, $line; $actual{$d} = $c }
close $psql;
my %errors;
open my $in, '<', $csv or die "$csv: $!\n";
while (my $line = <$in>) {
    chomp $line;
    my ($d, $c) = split /,/, $line;
    my $a = $actual{$d} or next;
    push @{ $errors{substr $d, 0, 4} }, abs($c / $a - 1);
}
for my $year (sort keys %errors) {
    my @e = sort { $a <=> $b } @{ $errors{$year} };
    printf "%s %3d days  median %.3f%%  worst %.3f%%\n", $year, scalar @e, 100 * $e[$#e / 2], 100 * $e[-1];
}

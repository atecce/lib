#!/usr/bin/perl
# tsla_operations.pl CACHE/1318605: Tesla's quarterly update decks' (8-K
# exhibits') operational summaries as Rust, for companies/tsla/operations.rs:
# each quarter's storage deployed (GWh), Supercharger stations and
# connectors, cumulative deliveries (millions) and active FSD subscriptions
# (millions), as the latest deck to show the quarter states it. Each deck
# shows five quarters ("Q3-2025 ... Q3-2026"), then a row a metric, its
# five figures, then the year on year. Warnings to standard error.
use strict;
use warnings;

my ($dir) = @ARGV;
die "usage: tsla_operations.pl CACHE/1318605\n" unless defined $dir && -d $dir;

my %rows = (
    storage_gwh => qr/Storage deployed \(GWh\)/,
    # Before mid-2023, in MWh (read as GWh below).
    storage_mwh => qr/Storage deployed \(MWh\)/,
    supercharger_stations => qr/Supercharger stations/,
    supercharger_connectors => qr/Supercharger connectors/,
    cumulative_deliveries_m => qr/Cumulative deliveries\s*(?:\(\d\))?\s*\(all-time; mil\)/,
    fsd_subscriptions_m => qr/Active FSD Subscriptions\s*(?:\(\d\))?\s*\(mil\)/,
);

my (%q, %from);
for my $file (sort glob "$dir/*/*.htm") {
    next if $file =~ m{/R\d+\.htm$|/index\.htm$};
    open my $h, '<', $file or next;
    my $t = do { local $/; <$h> };
    next unless $t =~ /Storage deployed/i;
    $t =~ s/<[^>]+>/ /g;
    $t =~ s/&#160;|&nbsp;/ /g;
    $t =~ s/&#\d+;/ /g;
    $t =~ s/\s+/ /g;
    # The operational summary's five quarters: the header before its first
    # row (production).
    my ($head) = $t =~ /((?:Q[1-4]-20\d\d\s+){5})(?:YoY\s+)?Model (?:3\/Y|S\/X) production/ or next;
    my @quarters = $head =~ /Q([1-4])-(20\d\d)/g;
    my @ends;
    while (my ($n, $y) = splice @quarters, 0, 2) { push @ends, sprintf '%04d-%02d', $y, $n * 3 }
    my ($acc) = $file =~ m{/(\d{18})/};
    for my $k (keys %rows) {
        my ($figs) = $t =~ /$rows{$k}\s*(?:\(\d\))?((?:\s+[\d,.]+|\s+-){5})/ or next;
        my @v = grep { length } split /\s+/, $figs;
        for my $i (0 .. 4) {
            next if $v[$i] eq '-';
            (my $x = $v[$i]) =~ s/,//g;
            # The latest deck's, where two show a quarter.
            next if $from{$ends[$i]}{$k} && $from{$ends[$i]}{$k} gt $acc;
            $from{$ends[$i]}{$k} = $acc;
            $q{$ends[$i]}{$k} = $x;
        }
    }
}
die "$dir: no operational summaries\n" unless %q;
# Storage in MWh, as GWh, where no deck gives the quarter in GWh.
for my $k (keys %q) {
    my $mwh = delete $q{$k}{storage_mwh};
    $q{$k}{storage_gwh} //= $mwh / 1000 if defined $mwh;
}

my @fields = qw(storage_gwh supercharger_stations supercharger_connectors cumulative_deliveries_m fsd_subscriptions_m);
print <<'RS';
//! Tesla's quarterly update decks' operational summaries (8-K exhibits),
//! each quarter as the latest deck to show it states it. Generated:
//! regenerate rather than edit (perl/tsla_operations.pl).

/// A quarter's operations (None where no deck shows the line).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quarter {
    /// The quarter's last day.
    pub date: chrono::NaiveDate,
    /// Energy storage deployed (GWh): Megapacks and Powerwalls.
    pub storage_gwh: Option<f64>,
    /// Supercharger stations and connectors at the quarter's end.
    pub supercharger_stations: Option<f64>,
    pub supercharger_connectors: Option<f64>,
    /// Vehicles delivered, all time (millions; with Robotaxis in service).
    pub cumulative_deliveries_m: Option<f64>,
    /// Active FSD subscriptions (millions).
    pub fsd_subscriptions_m: Option<f64>,
}

/// Every quarter shown, oldest first.
pub static QUARTERS: &[Quarter] = &[
RS
my %last = (3 => 31, 6 => 30, 9 => 30, 12 => 31);
for my $k (sort keys %q) {
    my ($y, $m) = split /-/, $k;
    printf "    Quarter { date: chrono::NaiveDate::from_ymd_opt(%d, %d, %d).unwrap(), %s },\n", $y, $m, $last{$m + 0},
        join ', ', map { "$_: " . (defined $q{$k}{$_} ? "Some($q{$k}{$_}_f64)" : 'None') } @fields;
}
print "];\n";
printf STDERR "%d quarters, %s to %s\n", scalar(keys %q), (sort keys %q)[0], (sort keys %q)[-1];

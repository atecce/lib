#!/usr/bin/perl
# eia861_rs.pl [CSV] [MIN-GWH]: utilities' yearly deliveries by class from
# the EIA-861 (examples/eia861_sales.rs's CSV; by default
# ~/optimates/data/utilities/eia861.csv) as Rust, for
# src/sources/utility_eia861.rs: a utility's bundled and delivery-only rows
# summed (what it delivered, whoever supplied it), energy-only suppliers left
# out, and only utilities that delivered at least MIN-GWH (2,000) in some
# year. A public federal source.
use strict;
use warnings;

my ($csv, $min) = (shift // "$ENV{HOME}/optimates/data/utilities/eia861.csv", shift // 2000);
open my $in, '<', $csv or die "$csv: $!\n";
<$in>;
my (%v, %name, %own, %states);
while (<$in>) {
    chomp;
    my ($y, $id, $name, $own, $states, $service, @n) = split /,/;
    next unless $service eq 'bundled' || $service eq 'delivery';
    # The EIA's statistical balancing rows ("Adjustment 2025"), not a utility.
    next if $name =~ /^Adjustment\b/;
    $v{$id}{$y}[$_] += $n[$_] for 0 .. 6;
    $name{$id} = $name; $own{$id} = $own;
    $states{$id}{$_}++ for split / /, $states;
}
my @keep = grep { my $id = $_; grep { $v{$id}{$_}[4] >= $min * 1000 } keys %{$v{$id}} } sort { $a <=> $b } keys %v;
(my $esc = sub { (my $s = shift) =~ s/\s+/ /g; $s =~ s/"/'/g; $s })->('');
print <<'RS';
//! Utilities' yearly deliveries by customer class from the EIA-861 (Form
//! EIA-861's sales to ultimate customers): what each delivered, its own
//! supply and other suppliers' alike, summed across its states. Utilities
//! that delivered at least 2 TWh in some year. A public federal source.
//! Generated: regenerate rather than edit (perl/eia861_rs.pl, from
//! examples/eia861_sales.rs's CSV).

/// A utility's year: MWh by class, all of it, customers, revenue (thousands
/// of dollars, its own sales and its delivery charges).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    pub id: u32,
    pub name: &'static str,
    pub ownership: &'static str,
    pub states: &'static str,
    pub year: i32,
    pub residential_mwh: f64,
    pub commercial_mwh: f64,
    pub industrial_mwh: f64,
    pub transportation_mwh: f64,
    pub total_mwh: f64,
    pub customers: f64,
    pub revenue_k: f64,
}

/// Every utility's years, by its EIA number, oldest first.
pub static YEARS: &[Year] = &[
RS
my $rows = 0;
for my $id (@keep) {
    my $st = join ' ', sort keys %{$states{$id}};
    for my $y (sort keys %{$v{$id}}) {
        my @n = @{$v{$id}{$y}};
        printf "    Year { id: %d, name: \"%s\", ownership: \"%s\", states: \"%s\", year: %d, residential_mwh: %.0f.0, commercial_mwh: %.0f.0, industrial_mwh: %.0f.0, transportation_mwh: %.0f.0, total_mwh: %.0f.0, customers: %.0f.0, revenue_k: %.0f.0 },\n",
            $id, $esc->($name{$id}), $own{$id}, $st, $y, @n;
        $rows++;
    }
}
print "];\n";
printf STDERR "%d utilities, %d rows\n", scalar @keep, $rows;

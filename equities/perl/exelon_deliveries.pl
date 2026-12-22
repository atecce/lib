#!/usr/bin/perl
# exelon_deliveries.pl CACHE/1109357 [UTILITY]: Exelon's utilities' electric
# retail deliveries by customer class (GWh), each year, from its combined
# 10-Ks' discussion of results ("Electric Retail Deliveries to Customers (in
# GWhs) 2025 2024 ..."), as CSV: utility,year,class,GWh. Each table is the
# utility's whose name comes nearest before it (ComEd, PECO, BGE, Pepco,
# DPL, ACE); a year shown twice (a 10-K's year and its prior) is the later
# 10-K's. UTILITY limits to one (PECO).
use strict;
use warnings;

my ($dir, $only) = @ARGV;
die "usage: exelon_deliveries.pl CACHE/1109357 [UTILITY]\n" unless defined $dir && -d $dir;
my @classes = ('Residential', 'Small commercial & industrial', 'Large commercial & industrial',
               'Public authorities & electric railroads', 'Total electric retail deliveries');
my $names = qr/\b(ComEd|PECO|BGE|Pepco|DPL|ACE)\b/;
my (%v, %from);
for my $file (sort glob "$dir/*/exc-*.htm") {
    my ($acc) = $file =~ m{/(\d{18})/};
    open my $h, '<', $file or next;
    my $t = do { local $/; <$h> };
    next unless $t =~ /Form\s+10-K|ANNUAL REPORT PURSUANT/i;
    $t =~ s/<[^>]+>/ /g; $t =~ s/&#160;|&nbsp;/ /g; $t =~ s/&amp;/&/g; $t =~ s/&#\d+;/ /g; $t =~ s/\s+/ /g;
    while ($t =~ /Retail Deliveries to (?:(\w+) )?Customers \(in GWhs\) (20\d\d) (20\d\d)/gi) {
        my ($state, $y1, $y0, $at) = ($1, $2, $3, $-[0]);
        my $before = substr $t, ($at > 4000 ? $at - 4000 : 0), ($at > 4000 ? 4000 : $at);
        my @n = $before =~ /$names/g or next;
        my $utility = $n[-1];
        next if $only && $utility ne $only;
        # A utility's table for one of its states (Delmarva's Delaware and
        # Maryland): kept apart.
        $utility .= " $state" if $state;
        my $table = substr $t, $at, 1500;
        for my $c (@classes) {
            my ($a, $b) = $table =~ /\Q$c\E(?: \(a\))? ([\d,]+) ([\d,]+)/ or next;
            s/,//g for $a, $b;
            for ([$y1, $a], [$y0, $b]) {
                my ($y, $x) = @$_;
                my $k = "$utility,$y,$c";
                next if $from{$k} && $from{$k} gt $acc;
                ($v{$k}, $from{$k}) = ($x, $acc);
            }
        }
    }
}
die "no delivery tables read\n" unless %v;
print "utility,year,class,GWh\n";
print "$_,$v{$_}\n" for sort keys %v;

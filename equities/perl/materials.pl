#!/usr/bin/perl
# materials.pl [--since YEAR] CACHE CIK...: companies as stocks of things,
# from their annual statements read by element (Elemental::statement): each
# fiscal year's revenue, gross margin, inventory days (inventories over a
# day's cost of revenue), capital spending and stock-based compensation as
# shares of revenue. The latest year of each company, largest first; then
# the group summed, year by year: the cycle (memory's inventories swelling
# and margins collapsing; capacity bought ahead of demand). A list of
# companies (an SEC code, hands' additions), not a definition of an
# industry.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Elemental;
use JSON::PP;

my $since = 2015;
if (@ARGV && $ARGV[0] eq '--since') { shift; $since = shift }
my ($cache, @ciks) = @ARGV;
die "usage: materials.pl [--since YEAR] CACHE CIK...\n" unless @ciks;

# A company's name and ticker, from its filing list.
sub who {
    my ($dir) = @_;
    open my $f, '<', "$dir/submissions.json" or return ('?', '?');
    my $j = eval { decode_json(do { local $/; <$f> }) } or return ('?', '?');
    return ($j->{name} // '?', $j->{tickers}[0] // '?');
}

# An annual statement's values by fiscal year end: { "YYYY-MM-DD" => {field => value} }.
sub annual {
    my ($dir, $want, $flow) = @_;
    my $s = eval { Elemental::statement($dir, $want, "$since-01-01", $flow) } or return {};
    my %by;
    for my $st (@{ $s->{statements} }) {
        next if $flow ne 'pit' && ($st->{months} // 0) != 12;
        $by{$st->{date}} = $st->{values};
    }
    return \%by;
}

my (%rows, %group);
for my $cik (@ciks) {
    my $dir = "$cache/$cik";
    next unless -d $dir;
    my ($name, $ticker) = who($dir);
    my $income = annual($dir, 'statements? of (?:operations|income|earnings)', 'quarter');
    my $balance = annual($dir, 'balance sheets?|financial (?:position|condition)', 'pit');
    my $flows = annual($dir, 'cash flows?', 'ytd');
    for my $date (sort keys %$income) {
        my $i = $income->{$date};
        my $rev = $i->{revenue} // next;
        next unless $rev > 0;
        # A cost printed in parentheses (NXP's) is read negative: its size.
        my $cost = defined $i->{cost_of_revenue} ? abs $i->{cost_of_revenue} : defined $i->{gross_profit} ? $rev - $i->{gross_profit} : undef;
        my $b = $balance->{$date} // {};
        my $c = $flows->{$date} // {};
        my $capex = $c->{purchases_related_to_property_and_equipment_and_intangible_assets};
        my $sbc = $c->{stock_based_compensation_expense};
        my %r = (rev => $rev, cost => $cost, inv => $b->{inventories}, capex => defined $capex ? abs $capex : undef,
                 sbc => $sbc, equity => $b->{stockholders_equity}, ni => $i->{net_income});
        $rows{$ticker}{$date} = \%r;
        my $year = substr($date, 0, 4) + (substr($date, 5, 2) >= 7 ? 0 : -1) + 1;   # the fiscal year by its end, mid-year rounded
        $year = substr($date, 0, 4);
        for my $k (keys %r) { $group{$year}{$k} += $r{$k} if defined $r{$k} && (defined $cost || $k ne 'cost') }
        $group{$year}{n}++;
        $group{$year}{cost_rev} += $rev if defined $cost;
        $group{$year}{inv_cost} += $cost if defined $cost && defined $r{inv};
        $group{$year}{inv_n} += $r{inv} if defined $cost && defined $r{inv};
        $group{$year}{capex_rev} += $rev if defined $r{capex};
        $group{$year}{sbc_rev} += $rev if defined $sbc;
    }
    $rows{$ticker}{name} = $name;
}

my $pct = sub { defined $_[0] && $_[1] ? sprintf('%5.1f%%', 100 * $_[0] / $_[1]) : '    —' };
my $days = sub { defined $_[0] && $_[1] ? sprintf('%4.0f', $_[0] / ($_[1] / 365)) : '   —' };
my @latest;
for my $t (keys %rows) {
    my ($d) = sort { $b cmp $a } grep { /^\d/ } keys %{ $rows{$t} };
    push @latest, [$t, $d, $rows{$t}{$d}] if $d;
}
printf "%-6s %-10s %10s %7s %9s %7s %7s\n", 'ticker', 'year end', 'revenue $M', 'margin', 'inv days', 'capex', 'SBC';
for my $l (sort { $b->[2]{rev} <=> $a->[2]{rev} } @latest) {
    my ($t, $d, $r) = @$l;
    printf "%-6s %-10s %10.0f %7s %9s %7s %7s\n", $t, $d, $r->{rev} / 1e6,
           defined $r->{cost} ? $pct->($r->{rev} - $r->{cost}, $r->{rev}) : '    —',
           $days->($r->{inv}, $r->{cost}), $pct->($r->{capex}, $r->{rev}), $pct->($r->{sbc}, $r->{rev});
}
print "\nthe group by calendar year of its fiscal year ends (summed):\n";
printf "%-5s %4s %11s %7s %9s %7s %7s\n", 'year', 'n', 'revenue $B', 'margin', 'inv days', 'capex', 'SBC';
for my $y (sort keys %group) {
    my $g = $group{$y};
    next if $g->{n} < 3;
    printf "%-5s %4d %11.1f %7s %9s %7s %7s\n", $y, $g->{n}, $g->{rev} / 1e9,
           $g->{cost_rev} ? $pct->($g->{cost_rev} - $g->{cost}, $g->{cost_rev}) : '    —',
           $days->($g->{inv_n}, $g->{inv_cost}), $pct->($g->{capex}, $g->{capex_rev}), $pct->($g->{sbc}, $g->{sbc_rev});
}

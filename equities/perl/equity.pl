#!/usr/bin/perl
# equity.pl [--events] CACHE/CIK...: each company's statements of
# stockholders' equity as roll-forwards (EquityRollForward.pm), every
# cached filing's: how many tie (start plus events is the end, to the
# million: clean surplus) and how many don't; with --events, the events
# summed over the latest year's roll-forwards by element, largest first
# (where equity moved: net income, stock-based compensation, buybacks).
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use EquityRollForward;

my $events = @ARGV && $ARGV[0] eq '--events' ? shift : undef;
for my $dir (@ARGV) {
    my (%seen, @all);
    for my $acc (sort glob "$dir/*") {
        next unless -d $acc;
        my $page = EquityRollForward::page_of($acc) or next;
        for my $r (EquityRollForward::roll_forwards($page)) {
            next if $seen{"$r->{from} $r->{to}"}++;
            push @all, $r;
        }
    }
    my @tie = grep { abs(EquityRollForward::gap($_)) <= 1_000_000 } @all;
    my ($cik) = $dir =~ m{(\d+)/?$};
    printf "%s: %d roll-forwards, %d tie (start + events = end)", $cik, scalar @all, scalar @tie;
    my @off = sort { abs(EquityRollForward::gap($b)) <=> abs(EquityRollForward::gap($a)) } grep { abs(EquityRollForward::gap($_)) > 1_000_000 } @all;
    printf "; worst off %s to %s by %.0fM", $off[0]{from}, $off[0]{to}, EquityRollForward::gap($off[0]) / 1e6 if @off;
    print "\n";
    next unless $events && @all;
    my ($latest) = sort { $b cmp $a } map { $_->{to} } @all;
    my %sum;
    for my $r (grep { $_->{to} gt sprintf('%04d', substr($latest, 0, 4) - 1) . substr($latest, 4) } @all) {
        $sum{"$_->[0]\t$_->[1]"} += $_->[2] for @{ $r->{events} };
    }
    for (sort { abs($sum{$b}) <=> abs($sum{$a}) } keys %sum) {
        my ($e, $l) = split /\t/;
        printf "  %10.0fM  %-40s %s\n", $sum{$_} / 1e6, substr($l, 0, 40), $e;
    }
}

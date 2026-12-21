#!/usr/bin/perl
# universal_notes.pl CACHE CIK...: the report pages companies share, found
# by intersection: each company's latest cached 10-K (its cover page, R1,
# says so), its FilingSummary's Statements and Notes pages by short name
# (normalized: case, numbering, punctuation, "and", plurals), counted once
# a company; the names in at least half the companies, most shared first.
# What every company files past the three statements is a universal (the
# equity statement, income taxes, earnings per share, leases…); what few
# do is a company's own.
use strict;
use warnings;

my ($cache, @ciks) = @ARGV;
die "usage: universal_notes.pl CACHE CIK...\n" unless @ciks;

sub normal {
    my $n = lc shift;
    $n =~ s/&amp;/and/g;
    $n =~ s/\(.*?\)//g;
    $n =~ s/^(?:note\s+)?\d+[.:]?\s*[-–—]?\s*//;
    $n =~ s/\b(?:consolidated|condensed|the|of|and|our|its|company's|statements?|notes?)\b//g;
    $n =~ s/[^a-z ]+/ /g;
    $n =~ s/\b(\w{4,})s\b/$1/g;
    $n =~ s/\s+/ /g;
    $n =~ s/^ | $//g;
    return $n;
}

my (%count, %example, $companies);
for my $cik (@ciks) {
    my ($latest, $period) = (undef, '');
    for my $acc (glob "$cache/$cik/*") {
        next unless -f "$acc/R1.htm" && -f "$acc/FilingSummary.xml";
        open my $c, '<', "$acc/R1.htm" or next;
        my $cover = do { local $/; <$c> };
        next unless $cover =~ />\s*10-K\s*</;
        my ($p) = $acc =~ m{(\d+)$};
        ($latest, $period) = ($acc, $p) if $p gt $period;
    }
    next unless $latest;
    $companies++;
    open my $f, '<', "$latest/FilingSummary.xml" or next;
    my $x = do { local $/; <$f> };
    my %seen;
    while ($x =~ m{<Report\b.*?<ShortName>([^<]+)</ShortName>.*?<MenuCategory>(Statements|Notes)</MenuCategory>.*?</Report>}gs) {
        my ($name, $kind) = ($1, $2);
        next if $name =~ /parenthetical/i;
        my $n = normal($name);
        next if !length $n || $seen{$n}++;
        $count{$n}++;
        $example{$n} //= "$kind: $name";
    }
}
die "no 10-K with report pages cached among the CIKs\n" unless $companies;
printf "%d companies; pages in at least half:\n", $companies;
for my $n (sort { $count{$b} <=> $count{$a} || $a cmp $b } grep { $count{$_} * 2 >= $companies } keys %count) {
    printf "%3d/%d  %s\n", $count{$n}, $companies, $example{$n};
}

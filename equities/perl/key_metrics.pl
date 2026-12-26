#!/usr/bin/perl
# key_metrics.pl [--sentences] CACHE/CIK | FILE.htm: a company's key metrics
# across its cached 10-Qs and 10-Ks (KeyMetrics.pm: the section where it
# states the operating metrics it measures itself by), found by recurrence:
# each table row's label (normalized), counted once a report, with the
# reports it first and last appears in and its figures in the latest. A
# metric a company stops reporting shows where it stops. Given a file, that
# report's section alone: its rows, and with --sentences its sentences
# with figures.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use KeyMetrics;

my $sentences = @ARGV && $ARGV[0] eq '--sentences' ? shift : undef;
# --series REGEX: instead, the metric whose label matches, a report a line:
# "period,figure", its first figure (the report's own period) as filed.
my $series;
if (@ARGV && $ARGV[0] eq '--series') { shift; $series = shift }
my $target = shift or die "usage: key_metrics.pl [--sentences] CACHE/CIK | FILE.htm\n";

sub slurp { open my $f, '<', $_[0] or return ''; local $/; <$f> }

if (-f $target) {
    my ($rows, $said) = KeyMetrics::read(slurp($target));
    print join("\t", @$_), "\n" for @$rows;
    if ($sentences) { print "\n"; print "$_\n" for @$said }
    exit;
}

# The cached periodic reports: a filing whose cover page (R1) says 10-Q or
# 10-K, read in its main document (the largest .htm that isn't an R page,
# an index or an exhibit), oldest first by period.
my @reports;
for my $acc (sort glob "$target/*") {
    next unless -d $acc && -f "$acc/R1.htm";
    my $cover = slurp("$acc/R1.htm");
    my ($form) = $cover =~ />\s*(10-[QK])\s*</ or next;
    my ($period) = $cover =~ /Document Period End Date.*?<td[^>]*>\s*([A-Z][a-z]{2,3}\.?\s+\d{1,2},\s+\d{4})/s;
    $period =~ s/\s+/ /g if $period;
    my ($main) = sort { -s $b <=> -s $a } grep { m{/[^/]+\.htm$} && !m{/R\d+\.htm$|index|ex-?\d|exhibit}i } glob "$acc/*.htm";
    push @reports, [$acc, $main, $form, $period // ''] if $main;
}
die "$target: no 10-Q or 10-K cached\n" unless @reports;
use Time::Piece;
for (@reports) {
    (my $p = $_->[3]) =~ s/\.//;
    $p =~ s/^Sept /Sep /;
    my $t = eval { Time::Piece->strptime($p, '%b %d, %Y') };
    $_->[4] = $t ? $t->ymd : '';
}
@reports = sort { $a->[4] cmp $b->[4] } @reports;

sub normal {
    my $l = lc shift;
    $l =~ s/\(\s*\d{1,2}\s*\)|[*†‡¹²³⁴⁵⁶⁷⁸⁹]//g;
    $l =~ s/&#?\w+;/ /g;
    $l =~ s/\s+/ /g;
    $l =~ s/^[\s:,.\-–—]+|[\s:,.\-–—]+$//g;
    return $l;
}
if (defined $series) {
    for my $r (@reports) {
        my ($rows) = KeyMetrics::read(slurp($r->[1]));
        my ($row) = grep { $_->[0] =~ /$series/i } @$rows or next;
        (my $v = $row->[1]) =~ s/[,\$\s%x]//g;
        $v = "-$1" if $v =~ /^\((.*)\)$/;
        print "$r->[4],$v\n";
    }
    exit;
}

my (%count, %first, %last, %latest, %shown);
my $with = 0;
for my $r (@reports) {
    my ($rows) = KeyMetrics::read(slurp($r->[1]));
    next unless @$rows;
    $with++;
    my %seen;
    for my $row (@$rows) {
        my ($label, @figures) = @$row;
        my $n = normal($label);
        next if length $n < 3;
        next if $seen{$n}++;
        $count{$n}++;
        $first{$n} //= $r->[4];
        $last{$n} = $r->[4];
        $latest{$n} = join '  ', @figures[0 .. ($#figures < 3 ? $#figures : 3)];
        $shown{$n} = $label;
    }
}
printf "%d reports (%s to %s), %d with a key metrics section\n", scalar @reports, $reports[0][4], $reports[-1][4], $with;
for my $n (sort { $count{$b} <=> $count{$a} || $first{$a} cmp $first{$b} } grep { $count{$_} >= 2 } keys %count) {
    printf "%3d  %s to %s  %-55s %s\n", $count{$n}, $first{$n}, $last{$n}, substr($shown{$n}, 0, 55), $latest{$n};
}

#!/usr/bin/perl
# recurring.pl [--min N] CACHE/CIK: the metrics a company reports in its
# results releases (the EX-99.1 exhibits exhibits.pl cached), found by
# recurrence, not by name: every table row of every release (Tables.pm),
# its label normalized (case, footnote marks, punctuation), counted once a
# release; the labels in at least N releases (default half of them, at
# least 3), most recurring first, each with how many releases carry it and
# its figures in the latest. What recurs quarter after quarter is what the
# company measures itself by: its statements' lines, and past them its
# operating metrics (customers, retention, deliveries).
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Tables;

my $min;
if (@ARGV && $ARGV[0] eq '--min') { shift; $min = shift }
my $dir = shift or die "usage: recurring.pl [--min N] CACHE/CIK\n";

# The cached exhibits, oldest first: a results release is an EX-99.1.
my @releases;
for my $acc (sort glob "$dir/*") {
    next unless -d $acc;
    my ($index) = glob "$acc/*-index.htm" or next;
    open my $i, '<', $index or next;
    my $html = do { local $/; <$i> };
    while ($html =~ m{<tr[^>]*>(.*?)</tr>}gsi) {
        my $row = $1;
        my @cells = map { s/<[^>]+>//gr =~ s/^\s+|\s+$//gr } $row =~ m{<td[^>]*>(.*?)</td>}gsi;
        my ($doc) = $row =~ m{href="[^"]*/([^/"]+)"}i or next;
        push @releases, "$acc/$doc" if @cells >= 4 && $cells[3] =~ /^EX-99\.1$/i && -s "$acc/$doc";
    }
}
die "$dir: no releases cached (exhibits.pl first)\n" unless @releases;
$min //= int(@releases / 2) > 3 ? int(@releases / 2) : 3;

# A label as compared: lower case, footnote marks ("(1)", "*", "¹") and
# punctuation at its ends gone, spaces collapsed.
sub normal {
    my $l = lc shift;
    $l =~ s/\(\s*\d{1,2}\s*\)|[*†‡¹²³⁴⁵⁶⁷⁸⁹]//g;
    $l =~ s/&#?\w+;/ /g;
    $l =~ s/[\s\x{a0}]+/ /g;
    $l =~ s/^[\s:,.\-–—]+|[\s:,.\-–—]+$//g;
    return $l;
}
# A cell that is a figure: "6,268", "(1,234)", "$ 12.5", "98%", "1.2x".
sub figure { $_[0] =~ /^\(?\$?\s*-?[\d,]*\.?\d+\s*\)?\s*(%|x)?$/ }

my (%releases_with, %latest, %shown);
for my $k (0 .. $#releases) {
    my %seen;
    for my $row (split /\n/, Tables::file($releases[$k])) {
        my ($label, @cells) = split /\t/, $row;
        next unless defined $label && @cells;
        my @figures = grep { figure($_) } map { s/^\s+|\s+$//gr } @cells;
        next unless @figures;
        my $n = normal($label);
        next if length $n < 3 || $n !~ /[a-z]/;
        $releases_with{$n}++ unless $seen{$n}++;
        if ($k == $#releases || !exists $latest{$n}) {
            $latest{$n} = join '  ', @figures[0 .. ($#figures < 3 ? $#figures : 3)];
            $shown{$n} = $label =~ s/\s+/ /gr;
        }
    }
}
my @labels = sort { $releases_with{$b} <=> $releases_with{$a} || $a cmp $b } grep { $releases_with{$_} >= $min } keys %releases_with;
printf "%d releases (%s to %s); %d labels in at least %d\n", scalar @releases,
       $releases[0] =~ m{/(\d+)/[^/]+$}, $releases[-1] =~ m{/(\d+)/[^/]+$}, scalar @labels, $min;
printf "%3d  %-60s %s\n", $releases_with{$_}, substr($shown{$_}, 0, 60), $latest{$_} for @labels;

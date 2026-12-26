#!/usr/bin/perl
# fetch_progress.pl [CIK...]: how far fetch_periodic.pl has got, a bar per
# company in the EDGAR cache (EDGAR_CACHE, else ~/optimates's or
# ~/.cache/edgar, whichever is there): its
# periodic reports with XBRL since 2009 (submissions.json's recent page)
# against the filings begun in the cache, and the report pages so far.
# Every company in the cache without CIKs. Read-only; run it under
# `watch -n 10` for a live view.
use strict;
use warnings;
use JSON::PP;

# EDGAR_CACHE, else the old Mac's place if it's here, else this Mac's.
my $cache = $ENV{EDGAR_CACHE} // (grep { -d } "$ENV{HOME}/optimates/data/edgar/cache", "$ENV{HOME}/.cache/edgar")[0]
    // "$ENV{HOME}/.cache/edgar";
my @dirs = @ARGV ? map { "$cache/$_" } @ARGV : grep { -s "$_/submissions.json" } glob "$cache/[0-9]*";
@dirs or die "no company's filings in $cache (EDGAR_CACHE)\n";
my $width = 30;
for my $dir (sort @dirs) {
    open my $h, '<', "$dir/submissions.json" or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent};
    my %want = map { (my $a = $r->{accessionNumber}[$_]) =~ s/-//g; ($a => 1) }
        grep { $r->{form}[$_] =~ m{^10-[KQ](/A)?$} && $r->{isXBRL}[$_] && ($r->{reportDate}[$_] || '') ge '2009-01-01' }
        0 .. $#{$r->{form}};
    my @begun = grep { $want{(split m{/}, $_)[-1]} } glob "$dir/0*";
    my $pages = () = map { glob "$_/R*.htm" } @begun;
    my ($n, $of) = (scalar @begun, scalar keys %want);
    my $fill = $of ? int($width * $n / $of) : $width;
    printf "%-6s [%s%s] %3d/%-3d %6d pages\n", $j->{tickers}[0] // (split m{/}, $dir)[-1],
        '#' x $fill, '.' x ($width - $fill), $n, $of, $pages;
}

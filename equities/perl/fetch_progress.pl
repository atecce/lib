#!/usr/bin/perl
# fetch_progress.pl [CIK...]: how far fetch_periodic.pl has got, a bar per
# company in the EDGAR cache (EDGAR_CACHE, else ~/optimates's or
# ~/.cache/edgar, whichever is there): its periodic reports with XBRL since
# 2009 (submissions.json and its older pages) against the filings begun in the
# cache, and the report pages so far. The last run's queue (queue.txt,
# fetch_periodic.pl's) puts its companies first, in order, those not begun
# as waiting, and a line of the whole: companies done, filings so far.
# Every company in the cache without CIKs. Read-only; run it under
# `watch -n 10` for a live view.
use strict;
use warnings;
use JSON::PP;

# EDGAR_CACHE, else the old Mac's place if it's here, else this Mac's.
my $cache = $ENV{EDGAR_CACHE} // (grep { -d } "$ENV{HOME}/optimates/data/edgar/cache", "$ENV{HOME}/.cache/edgar")[0]
    // "$ENV{HOME}/.cache/edgar";
my $width = 30;

sub json {
    open my $h, '<', $_[0] or return;
    return eval { decode_json(do { local $/; <$h> }) };
}

# A company's [ticker, filings begun, filings wanted, pages], or undef
# before its submissions are in.
sub company {
    my ($dir) = @_;
    my $j = json("$dir/submissions.json") or return;
    # The recent page and every older page fetched beside it: a company
    # with many filings (Form 4s) keeps its earlier reports there.
    my %want;
    for my $r ($j->{filings}{recent}, map { json($_) // () } glob "$dir/CIK*-submissions-*.json") {
        $want{$_} = 1 for map { (my $a = $r->{accessionNumber}[$_]) =~ s/-//g; $a }
            grep { $r->{form}[$_] =~ m{^10-[KQ](/A)?$} && $r->{isXBRL}[$_] && ($r->{reportDate}[$_] || '') ge '2009-01-01' }
            0 .. $#{$r->{form} // []};
    }
    my @begun = grep { $want{(split m{/}, $_)[-1]} } glob "$dir/0*";
    my $pages = () = map { glob "$_/R*.htm" } @begun;
    return [$j->{tickers}[0] // (split m{/}, $dir)[-1], scalar @begun, scalar keys %want, $pages];
}

sub bar {
    my ($ticker, $n, $of, $pages) = @_;
    my $fill = $of ? int($width * $n / $of) : $width;
    printf "%-6s [%s%s] %3d/%-3d %6d pages\n", $ticker, '#' x $fill, '.' x ($width - $fill), $n, $of, $pages;
}

my %cik_of;
if (my $t = json("$cache/company_tickers.json")) { %cik_of = map { uc $_->{ticker} => $_->{cik_str} } values %$t }

# The queue's companies, in order; then any other company in the cache.
my @queue;
if (!@ARGV && open my $q, '<', "$cache/queue.txt") { chomp(@queue = grep { /\S/ } <$q>) }
my %queued = map { ($cik_of{$_} // '') => 1 } @queue;
my @others = @ARGV ? map { "$cache/$_" } @ARGV
    : grep { !$queued{(split m{/}, $_)[-1]} && -s "$_/submissions.json" } glob "$cache/[0-9]*";
@queue || @others or die "no company's filings in $cache (EDGAR_CACHE)\n";

my ($done, $going, $waiting, $filings, $pages) = (0, 0, 0, 0, 0);
for my $ticker (@queue) {
    my $c = defined $cik_of{$ticker} ? company("$cache/$cik_of{$ticker}") : undef;
    if (!$c) { printf "%-6s [%s] waiting\n", $ticker, ' ' x $width; $waiting++; next }
    bar($ticker, @$c[1 .. 3]);
    $c->[1] >= $c->[2] ? $done++ : $going++;
    $filings += $c->[1];
    $pages += $c->[3];
}
bar(@$_) for grep { defined } map { company($_) } sort @others;
printf "\n%d of %d companies done, %d downloading, %d waiting; %d filings and %d pages so far\n",
    $done, scalar @queue, $going, $waiting, $filings, $pages if @queue;

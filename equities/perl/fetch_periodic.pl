#!/usr/bin/perl
# fetch_periodic.pl [--since DAY] TICKER...: each company's periodic
# reports into the EDGAR cache (EDGAR_CACHE, by default ~/optimates's), as
# elemental.pl reads them: CACHE/CIK/submissions.json and its older pages
# (CIK...-submissions-NNN.json), then every 10-K and 10-Q (and their
# amendments) with XBRL, on or after DAY (default 2009-01-01), whole, by
# fetch_filing.sh. The ticker's CIK from the SEC's company_tickers.json,
# kept in the cache. EDGAR_CONTACT ("Name email") is the User-Agent the
# SEC asks for; its pace (ten requests a second) is fetch_filing.sh's and
# this script's. One company at a time: never two of these at once.
# Prints "TICKER CIK N filings", then fetch_filing.sh's lines.
use strict;
use warnings;
use FindBin;
use HTTP::Tiny;
use JSON::PP;
use File::Path qw(make_path);
use Time::HiRes qw(sleep);

my $since = '2009-01-01';
if (@ARGV && $ARGV[0] eq '--since') { shift; $since = shift // die "--since DAY\n" }
@ARGV or die "usage: fetch_periodic.pl [--since DAY] TICKER...\n";
my $contact = $ENV{EDGAR_CONTACT} or die "EDGAR_CONTACT ('Name email') is the SEC's User-Agent\n";
my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
make_path($cache);
my $http = HTTP::Tiny->new(agent => $contact, timeout => 60);

# A URL's body into a file, whole or not at all; kept if there already
# unless $fresh. Paced under the SEC's ten a second.
sub get {
    my ($url, $file, $fresh) = @_;
    return 1 if !$fresh && -s $file;
    sleep 0.15;
    my $r = $http->get($url);
    $r->{success} or do { warn "$url: $r->{status} $r->{reason}\n"; return 0 };
    open my $h, '>', "$file.tmp.$$" or die "$file: $!\n";
    print $h $r->{content};
    close $h;
    rename "$file.tmp.$$", $file or die "$file: $!\n";
    return 1;
}

sub json {
    my ($file) = @_;
    open my $h, '<', $file or die "$file: $!\n";
    return decode_json(do { local $/; <$h> });
}

# The SEC's tickers, refreshed once a day.
my $tickers = "$cache/company_tickers.json";
get('https://www.sec.gov/files/company_tickers.json', $tickers, !-e $tickers || -M $tickers > 1) or die "no company_tickers.json\n";
my %cik_of = map { uc $_->{ticker} => $_->{cik_str} } values %{json($tickers)};

# The run's tickers, in order, for fetch_progress.pl: what's still to come.
open my $queue, '>', "$cache/queue.txt" or die "$cache/queue.txt: $!\n";
print $queue map { uc($_) . "\n" } @ARGV;
close $queue;

for my $ticker (map { uc } @ARGV) {
    my $cik = $cik_of{$ticker} or do { warn "$ticker: not in the SEC's tickers\n"; next };
    my $dir = "$cache/$cik";
    make_path($dir);
    my $padded = sprintf 'CIK%010d', $cik;
    # Always fresh: new filings appear in it.
    get("https://data.sec.gov/submissions/$padded.json", "$dir/submissions.json", 1) or next;
    my $j = json("$dir/submissions.json");
    my @pages = ($j->{filings}{recent});
    for my $older (@{$j->{filings}{files} // []}) {
        get("https://data.sec.gov/submissions/$older->{name}", "$dir/$older->{name}") or next;
        push @pages, json("$dir/$older->{name}");
    }
    my @accessions;
    for my $r (@pages) {
        for my $i (0 .. $#{$r->{form} // []}) {
            next unless $r->{form}[$i] =~ m{^10-[KQ](/A)?$};
            next unless $r->{isXBRL}[$i];
            next if ($r->{reportDate}[$i] || '') lt $since;
            push @accessions, $r->{accessionNumber}[$i];
        }
    }
    print "$ticker $cik ", scalar(@accessions), " filings\n";
    system("$FindBin::Bin/fetch_filing.sh", $cik, @accessions) if @accessions;
}

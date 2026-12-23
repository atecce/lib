#!/usr/bin/perl
# fetch_concept.pl CONTACT CACHE/CIK ELEMENT...: each us-gaap ELEMENT's
# every fact the company has filed, from EDGAR's company-concept API
# (data.sec.gov/api/xbrl/companyconcept), into CACHE/CIK/concept-ELEMENT.json,
# with CONTACT as the SEC's User-Agent and its pace. One request a company
# and element: the element wherever it sits in a filing's pages
# (RevenueRemainingPerformanceObligation, the backlog, moves from note to
# note between companies and years). The whole facts only, no dimensions.
# Prints what it fetched.
use strict;
use warnings;
use HTTP::Tiny;
use Time::HiRes qw(sleep);

my ($contact, $dir, @elements) = @ARGV;
die "usage: fetch_concept.pl CONTACT CACHE/CIK ELEMENT...\n" unless @elements && -d $dir;
my ($cik) = $dir =~ m{(\d+)/?$} or die "$dir: no CIK at its end\n";
my $http = HTTP::Tiny->new(agent => $contact, timeout => 30);
for my $e (@elements) {
    sleep 0.15;
    my $url = sprintf 'https://data.sec.gov/api/xbrl/companyconcept/CIK%010d/us-gaap/%s.json', $cik, $e;
    my $r = $http->get($url);
    if ($r->{status} == 404) { print "$cik $e: none filed\n"; next }
    $r->{success} or do { warn "$cik $e: HTTP $r->{status}\n"; next };
    open my $o, '>', "$dir/concept-$e.json" or die "$dir/concept-$e.json: $!\n";
    print $o $r->{content};
    close $o;
    print "$cik $e: ", length($r->{content}), " bytes\n";
}

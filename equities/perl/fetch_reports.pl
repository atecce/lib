#!/usr/bin/perl
# fetch_reports.pl CONTACT CACHE/CIK REPORT-REGEX: each cached filing's
# report page (FilingSummary.xml's R page) whose short name matches the
# regex (case-insensitive; never a Parenthetical one), fetched from EDGAR
# where the cache lacks it, with CONTACT as the SEC's User-Agent and its
# pace: a schedule beyond the statements (Robinhood's revenue by source)
# for elemental.pl to read. Prints how many it fetched.
use strict;
use warnings;
use HTTP::Tiny;
use Time::HiRes qw(sleep);

my ($contact, $dir, $want) = @ARGV;
die "usage: fetch_reports.pl CONTACT CACHE/CIK REPORT-REGEX\n" unless defined $want && -d $dir;
my ($cik) = $dir =~ m{(\d+)/?$} or die "$dir: no CIK at its end\n";
$cik += 0;
my $http = HTTP::Tiny->new(agent => $contact, timeout => 30);
my $fetched = 0;
for my $acc (sort glob "$dir/*") {
    my $summary = "$acc/FilingSummary.xml";
    next unless -f $summary;
    open my $s, '<', $summary or next;
    my $xml = do { local $/; <$s> };
    close $s;
    while ($xml =~ m{<Report\b.*?<HtmlFileName>([^<]+)</HtmlFileName>.*?<ShortName>([^<]+)</ShortName>.*?</Report>}gs) {
        my ($file, $name) = ($1, $2);
        next if $name =~ /parenthetical/i || $name !~ /$want/i || -s "$acc/$file";
        my ($a) = $acc =~ m{(\d+)$};
        sleep 0.15;
        my $r = $http->get("https://www.sec.gov/Archives/edgar/data/$cik/$a/$file");
        next unless $r->{success};
        # Whole or not at all: another reader of the cache never sees half.
        open my $o, '>', "$acc/$file.tmp.$$" or die "$acc/$file: $!\n";
        print $o $r->{content};
        close $o or die "$acc/$file: $!\n";
        rename "$acc/$file.tmp.$$", "$acc/$file" or die "$acc/$file: $!\n";
        $fetched++;
        last;
    }
}
print "$fetched fetched\n";

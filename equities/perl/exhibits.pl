#!/usr/bin/perl
# exhibits.pl CONTACT CACHE/CIK [TYPE-REGEX]: each results 8-K's exhibits
# (item 2.02: results_8ks.pl's), fetched into the cache beside the 8-K
# (CACHE/CIK/<accession>/<document>), where the cache lacks them: by
# default the press release, EX-99.1, where companies report the metrics
# their statements don't carry (customers, deliveries, retention). From
# each filing's index on EDGAR, with CONTACT as the SEC's User-Agent and
# its pace. Prints "accession document" for each exhibit cached, then how
# many it fetched.
use strict;
use warnings;
use FindBin;
use HTTP::Tiny;
use Time::HiRes qw(sleep);

my ($contact, $dir, $want) = @ARGV;
die "usage: exhibits.pl CONTACT CACHE/CIK [TYPE-REGEX]\n" unless defined $dir && -d $dir;
$want //= '^EX-99\.1$';
my ($cik) = $dir =~ m{(\d+)/?$} or die "$dir: no CIK at its end\n";
$cik += 0;
my $http = HTTP::Tiny->new(agent => $contact, timeout => 30);
my @json = grep { -f } "$dir/submissions.json", glob("$dir/CIK*-submissions-*.json");
open my $list, '-|', $^X, "$FindBin::Bin/results_8ks.pl", @json or die "results_8ks.pl: $!\n";
my $fetched = 0;
while (my $line = <$list>) {
    my (undef, $accession) = split ' ', $line;
    (my $acc = $accession) =~ s/-//g;
    my $path = "$dir/$acc";
    mkdir $path;
    # The filing's index: a table of its documents, each with its type.
    my $index = "$path/$accession-index.htm";
    unless (-s $index) {
        sleep 0.15;
        my $r = $http->get("https://www.sec.gov/Archives/edgar/data/$cik/$acc/$accession-index.htm");
        unless ($r->{success}) { warn "$accession: index, HTTP $r->{status}\n"; next }
        # Whole or not at all: another reader of the cache never sees half.
        open my $o, '>', "$index.tmp.$$" or die "$index: $!\n";
        print $o $r->{content};
        close $o or die "$index: $!\n";
        rename "$index.tmp.$$", $index or die "$index: $!\n";
    }
    open my $i, '<', $index or next;
    my $html = do { local $/; <$i> };
    close $i;
    while ($html =~ m{<tr[^>]*>(.*?)</tr>}gsi) {
        my $row = $1;
        my @cells = map { s/<[^>]+>//gr =~ s/^\s+|\s+$//gr } $row =~ m{<td[^>]*>(.*?)</td>}gsi;
        my ($href) = $row =~ m{href="([^"]+)"}i or next;
        next unless @cells >= 4 && $cells[3] =~ /$want/i;
        my ($doc) = $href =~ m{([^/]+)$};
        next if $doc =~ /^\d{10}-\d\d-\d{6}-index/;
        unless (-s "$path/$doc") {
            sleep 0.15;
            my $r = $http->get("https://www.sec.gov/Archives/edgar/data/$cik/$acc/$doc");
            unless ($r->{success}) { warn "$accession: $doc, HTTP $r->{status}\n"; next }
            open my $o, '>', "$path/$doc.tmp.$$" or die "$path/$doc: $!\n";
            print $o $r->{content};
            close $o or die "$path/$doc: $!\n";
            rename "$path/$doc.tmp.$$", "$path/$doc" or die "$path/$doc: $!\n";
            $fetched++;
        }
        print "$acc $doc\n";
    }
}
print "$fetched fetched\n";

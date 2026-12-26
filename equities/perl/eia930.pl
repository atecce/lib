#!/usr/bin/perl
# eia930.pl [--ba] PARENT:SUB...: hourly demand from the EIA's grid monitor
# (Form EIA-930, api.eia.gov v2) into DATA/eia930/ (EIA930_DATA, by default
# ~/optimates/data/eia930), a CSV a zone, "hour,MWh" oldest first, hours in
# UTC ("2026-12-21T05"). PARENT:SUB is a balancing authority and its
# subregion (PJM:PE, PECO's zone; PJM:DOM, Dominion's; MISO:..., ERCO:...);
# with --ba, a balancing authority's own demand (PJM, ERCO, CISO), named
# BA only. Incremental: a file's last hour on. A public federal source.
#
# The key: EIA_KEY_FILE, else ~/eia_key, else /keybase/private/atec/etc/eia/api-key.
# The API takes it in the URL only; it's never printed. Pages of 5,000
# rows, a second apart.
use strict;
use warnings;
use JSON::PP;
use Time::HiRes qw(sleep);

my $ba = @ARGV && $ARGV[0] eq '--ba' ? shift : undef;
die "usage: eia930.pl [--ba] PARENT:SUB... (PJM:PE)\n" unless @ARGV;
my ($keyfile) = grep { -r } ($ENV{EIA_KEY_FILE} // ()), "$ENV{HOME}/eia_key", '/keybase/private/atec/etc/eia/api-key';
die "no EIA key file\n" unless $keyfile;
open my $kh, '<', $keyfile or die "$keyfile: $!\n";
(my $key = do { local $/; <$kh> }) =~ s/\s+//g;
my $dir = $ENV{EIA930_DATA} // "$ENV{HOME}/optimates/data/eia930";
mkdir $dir unless -d $dir;

for my $zone (@ARGV) {
    my ($parent, $sub) = split /:/, $zone;
    my $file = "$dir/" . ($ba ? $parent : "$parent-$sub") . ".csv";
    my %have;
    if (open my $in, '<', $file) { while (<$in>) { chomp; my ($h, $v) = split /,/; $have{$h} = $v } }
    my ($last) = sort { $b cmp $a } keys %have;
    my ($route, $facets) = $ba
        ? ('electricity/rto/region-data', "facets[respondent][]=$parent&facets[type][]=D")
        : ('electricity/rto/region-sub-ba-data', "facets[parent][]=$parent&facets[subba][]=$sub");
    my ($offset, $got) = (0, 0);
    while (1) {
        my $url = "https://api.eia.gov/v2/$route/data/?api_key=$key&frequency=hourly&data[0]=value&$facets"
                . ($last ? "&start=$last" : '') . "&sort[0][column]=period&sort[0][direction]=asc&offset=$offset&length=5000";
        $url =~ s/\[/%5B/g; $url =~ s/\]/%5D/g;
        # By curl: the EIA's firewall refuses other clients' user agents
        # (HTTP::Tiny's, a script's own name) with a 403.
        open my $c, '-|', 'curl', '-s', '--max-time', '60', '-w', '\n%{http_code}', $url or die "curl: $!\n";
        my $body = do { local $/; <$c> };
        close $c;
        my ($content, $code) = $body =~ /^(.*)\n(\d{3})$/s or die "$zone: no response\n";
        die "$zone: HTTP $code\n" unless $code == 200;
        my $d = decode_json($content)->{response};
        my $rows = $d->{data} // [];
        for (@$rows) { next unless defined $_->{value}; $have{$_->{period}} = $_->{value}; $got++ }
        $offset += @$rows;
        last if @$rows < 5000 || $offset >= ($d->{total} // 0);
        sleep 1;
    }
    open my $out, '>', "$file.tmp" or die "$file: $!\n";
    print $out "$_,$have{$_}\n" for sort keys %have;
    close $out;
    rename "$file.tmp", $file or die "$file: $!\n";
    my @h = sort keys %have;
    printf "%s: %d hours (%d read), %s to %s\n", $zone, scalar @h, $got, $h[0] // '-', $h[-1] // '-';
}

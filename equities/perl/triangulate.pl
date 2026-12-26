#!/usr/bin/perl
# triangulate.pl SPEC MAPPING ISSUER-TICKER FILE.htm ...: each filing's
# statement read from its text (statement.pl) against the XBRL facts the
# store holds for the same items and day (psql, STORE_URL or the local
# store): for each field the mapping names ("Item field" a line, as the
# ticker's impl_reported! lists them), agree or differ.
use strict; use warnings;
use FindBin;
my ($spec, $mapping, $ticker, @files) = @ARGV;
die "usage: triangulate.pl SPEC MAPPING TICKER FILE.htm ...\n" unless @files;
my %item_of;
open my $m, '<', $mapping or die "$mapping: $!\n";
while (<$m>) { s/#.*//; my ($item, $field) = split; $item_of{$field} = $item if $field }
my $url = $ENV{STORE_URL} // 'host=localhost dbname=financials';
my %fact;   # "item day" → value, the latest filing's
for (`psql "$url" -At -F'\t' -c "SELECT f.item, f.period_end, f.value FROM fact f JOIN filing fi USING (accession) WHERE f.issuer_id = (SELECT issuer_id FROM listing WHERE ticker = '$ticker' LIMIT 1) AND f.period = 'pit' ORDER BY fi.filed_at"`) {
    chomp; my ($item, $day, $value) = split /\t/; $fact{"$item $day"} = $value;
}
my ($agree, $differ, $none) = (0, 0, 0);
for my $file (@files) {
    my ($y, $mo, $d) = $file =~ /(\d{4})(\d\d)(\d\d)\.htm$/ or next;
    my $day = "$y-$mo-$d";
    my $rust = `"$FindBin::Bin/statement.pl" "$spec" "$file" $day 2>/dev/null`;
    if ($? || !$rust) { print "$day: no statement read\n"; next }
    my @diff;
    while ($rust =~ /^\s+(\w+): (?:Some\()?(-?[\d_]+)\.0\)?,$/mg) {
        my ($field, $v) = ($1, $2); $v =~ s/_//g;
        my $item = $item_of{$field} or next;
        my $x = $fact{"$item $day"};
        if (!defined $x) { $none++; next }
        # Under half a million apart: rounding (a filing in thousands against
        # a later one's comparison in millions).
        if (abs($x - $v) < 500_000) { $agree++ } else { $differ++; push @diff, sprintf("%s (%s): text %s, XBRL %s", $field, $item, $v, $x) }
    }
    print "$day: ", @diff ? join("; ", @diff) : "agrees", "\n";
}
print "\n$agree fields agree, $differ differ, $none with no XBRL fact for the day\n";

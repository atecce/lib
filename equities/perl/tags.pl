#!/usr/bin/perl
# tags.pl FILE.htm [LABEL-REGEX]: each table row's label and the XBRL
# element its first tagged figure reports (inline XBRL: ix:nonFraction's
# name), as "label<TAB>element": which tag a line as filed is, for the
# items' canon (us-gaap's elements; a company's own where it has no
# standard one).
use strict; use warnings;
my ($file, $want) = @ARGV;
local $/;
open my $h, '<', $file or die "$file: $!\n";
my $html = <$h>;
while ($html =~ m{<tr\b[^>]*>(.*?)</tr>}gsi) {
    my $row = $1;
    my ($tag) = $row =~ /<ix:nonFraction\b[^>]*\bname="([^"]+)"/i or next;
    my ($first) = $row =~ m{<t[dh]\b[^>]*>(.*?)</t[dh]>}si;
    (my $label = $first // '') =~ s/<[^>]+>//g;
    $label =~ s/&#160;|&nbsp;|\xc2\xa0/ /g; $label =~ s/&#8217;|&#x2019;|\xe2\x80\x99/'/g; $label =~ s/&amp;/&/g;
    $label =~ s/\s+/ /g; $label =~ s/^ | $//g; $label =~ s/(\s*\(\d\))+$//;
    next if defined $want && $label !~ /$want/;
    print "$label\t$tag\n";
}

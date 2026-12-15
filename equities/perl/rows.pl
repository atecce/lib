#!/usr/bin/perl
# rows.pl FILING-DIR [REGEX]: an EDGAR filing's rendered statement rows (its
# R pages, as cached: edgar/cache/<cik>/<accession>/), one per line, "R4
# element | label", those whose element or label match REGEX (ignoring
# case) if given: what an item's label or element would read there.
use strict;
use warnings;

my ($dir, $pattern) = @ARGV;
die "usage: rows.pl FILING-DIR [REGEX]\n" unless $dir;
my $match = defined $pattern ? qr/$pattern/i : qr//;
opendir my $d, $dir or die "$dir: $!\n";
my @pages = sort { ($a =~ /(\d+)/)[0] <=> ($b =~ /(\d+)/)[0] } grep { /^R\d+\.htm$/ } readdir $d;
closedir $d;
for my $page (@pages) {
    open my $h, '<', "$dir/$page" or die "$dir/$page: $!\n";
    my $html = do { local $/; <$h> };
    close $h;
    (my $name = $page) =~ s/\.htm$//;
    while ($html =~ /defref_([\w-]+)',\s*window\s*\);\s*">([^<]*)</g) {
        my ($element, $label) = ($1, $2);
        $label =~ s/&amp;/&/g;
        $label =~ s/&nbsp;/ /g;
        my $row = "$element | $label";
        print "$name $row\n" if $row =~ $match;
    }
}

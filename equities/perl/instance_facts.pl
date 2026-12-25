#!/usr/bin/perl
# instance_facts.pl ELEMENT INSTANCE.xml...: an element's facts as a filing's
# own XBRL instance states them, for where EDGAR's company facts lag a
# filing (Digital Realty's 2026 10-Qs: filed in XBRL, absent from its
# companyfacts.json). One line a fact without dimensions (the entity's
# whole, not a segment or a legal entity's): start, end (or the instant),
# value, the instance's file name, tab-separated. ELEMENT is prefixed
# ("us-gaap:Revenues").
use strict;
use warnings;
use File::Basename qw(basename);

my $element = shift // die "usage: instance_facts.pl ELEMENT INSTANCE.xml...\n";
for my $file (@ARGV) {
    open my $fh, '<', $file or die "$file: $!\n";
    my $x = do { local $/; <$fh> };
    my %period;   # context id => [start, end], undimensioned contexts only
    while ($x =~ m{<(?:xbrli:)?context\s+id="([^"]+)">(.*?)</(?:xbrli:)?context>}gs) {
        my ($id, $body) = ($1, $2);
        next if $body =~ /<(?:xbrli:)?segment/;
        if ($body =~ m{<(?:xbrli:)?startDate>([^<]+)</(?:xbrli:)?startDate>\s*<(?:xbrli:)?endDate>([^<]+)</}s) { $period{$id} = [$1, $2] }
        elsif ($body =~ m{<(?:xbrli:)?instant>([^<]+)</}) { $period{$id} = ['', $1] }
    }
    my %seen;
    while ($x =~ m{<\Q$element\E\b([^>]*)>\s*([-\d.]+)\s*</\Q$element\E>}gs) {
        my ($attrs, $v) = ($1, $2);
        my ($ctx) = $attrs =~ /contextRef="([^"]+)"/ or next;
        my $p = $period{$ctx} or next;
        next if $seen{"@$p"}++;
        print join("\t", $p->[0], $p->[1], $v, basename($file)), "\n";
    }
}

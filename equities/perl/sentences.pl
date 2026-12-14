#!/usr/bin/perl
# sentences.pl PATTERN FILE.htm...: each filing's sentences (its visible
# text, tags out, whitespace collapsed) that match PATTERN: a name in
# Patterns.pm or, failing that, a regex. "FILE: sentence", a line each.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Patterns;

my $want = shift // die "usage: sentences.pl PATTERN FILE.htm...\n";
my $re = exists $Patterns::PATTERN{$want} ? Patterns::pattern($want) : qr/$want/i;

for my $file (@ARGV) {
    open my $h, '<', $file or do { warn "$file: $!\n"; next };
    my $html = do { local $/; <$h> };
    close $h;
    print "$file: $_\n" for grep { $_ =~ $re } sentences($html);
}

# A document's visible text as sentences.
sub sentences {
    my ($html) = @_;
    $html =~ s/<(script|style)\b.*?<\/\1>//gsi;
    $html =~ s/<[^>]+>/ /g;
    $html =~ s/&#160;|&nbsp;|&#xa0;|\xc2\xa0/ /gi;
    $html =~ s/&#8217;|&#x2019;|&#146;|\xe2\x80\x99/'/gi;
    $html =~ s/&amp;/&/g;
    $html =~ s/\s+/ /g;
    # A sentence ends at a period, before a space and a capital, not after
    # an abbreviation's single letter or "Inc".
    return split /(?<=[^A-Z]\.)(?<!\bInc\.)(?<!\bNo\.)\s+(?=[A-Z])/, $html;
}

package Sentences;
# A filing's HTML as text and the text as sentences, for the readers of
# what filings say in words (releases_rs.pl, agreements_rs.pl).
use strict;
use warnings;
use utf8;

# A document's text: tags out, entities decoded, whitespace one space; a
# block's end (a paragraph, a cell, a list item) a sentence's end.
sub text_of {
    my ($html) = @_;
    $html =~ s{<(script|style)\b.*?</\1>}{}gis;
    $html =~ s{</?(p|div|tr|li|br|h\d|table)\b[^>]*>}{\n}gi;
    $html =~ s{</t[dh]>}{ }gi;
    $html =~ s{<[^>]+>}{}g;
    $html =~ s/&nbsp;|&#160;|&#xa0;/ /gi;
    $html =~ s/&amp;/&/g; $html =~ s/&lt;/</g; $html =~ s/&gt;/>/g; $html =~ s/&quot;/"/g;
    $html =~ s/&rsquo;|&lsquo;/'/g; $html =~ s/&rdquo;|&ldquo;/"/g; $html =~ s/&mdash;/—/g; $html =~ s/&ndash;/–/g;
    $html =~ s/&#(\d+);/chr($1)/ge;
    $html =~ s/&#x([0-9a-f]+);/chr(hex $1)/gei;
    return $html;
}

# Sentences: split at a block's end, at a full stop (or one inside a
# closing quote) before a capital or a quote, and at a bullet: a headline
# and its summary's points apart, a quote apart from the outlook after it.
# (The bullets are characters, this file `use utf8`: before it was a
# module, its source's bullets were bytes and never matched.)
sub sentences {
    my ($text) = @_;
    my @out;
    for my $block (split /\n+/, $text) {
        $block =~ s/\s+/ /g;
        $block =~ s/^\s+|\s+$//g;
        next if length $block < 20;
        for my $part (split /\s*[•◦▪●]\s*/, $block) {
            push @out, grep { length > 15 } split /(?<=[.;])["”’]?\s+(?=["“A-Z])|(?<=[.;]["”’])\s+/, $part;
        }
    }
    return @out;
}

1;

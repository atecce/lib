#!/usr/bin/perl
# html_text.pl < HTML: a page's text, as a reader would see it: scripts,
# styles and tags dropped, block elements as line breaks, entities
# decoded, runs of spaces as one. For quoting an archived document
# (fetch_document.sh, provenance-check.pl).
use strict;
use warnings;
use HTML::Entities qw(decode_entities);
binmode STDOUT, ':utf8';
local $/;
my $h = <STDIN> // '';
utf8::decode($h);
$h =~ s{<(script|style|noscript|svg|template)\b.*?</\1\s*>}{ }gis;
$h =~ s{<!--.*?-->}{ }gs;
$h =~ s{<(?:br|/?(?:p|div|li|ul|ol|tr|td|th|table|h[1-6]|section|article|header|footer|dd|dt))\b[^>]*>}{\n}gi;
$h =~ s{<[^>]*>}{ }g;
$h = decode_entities($h);
$h =~ s/\x{a0}/ /g;
$h =~ s/[ \t]+/ /g;
$h =~ s/ *\n[\s]*/\n/g;
print $h;

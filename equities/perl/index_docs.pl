#!/usr/bin/perl
# index_docs.pl INDEX.htm: an EDGAR filing index's documents, "file type" a
# line, in its order (the form's own document first): the link's file
# (through the inline XBRL viewer's /ix?doc= or not), then the next cell's
# type (10-K, EX-99.1).
use strict;
use warnings;

my $html = do { local $/; <> };
for my $row ($html =~ m{<tr\b.*?</tr>}gs) {
    my ($file) = $row =~ m{href="(?:/ix\?doc=)?/Archives/edgar/data/\d+/\d+/([^"/]+\.htm)"} or next;
    my ($type) = $row =~ m{</a>.*?</td>\s*<td[^>]*>\s*([^<]*?)\s*</td>}s;
    print "$file ", ($type // ''), "\n";
}

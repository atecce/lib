package Tables;
# A filing's HTML tables as text: a row a line, its cells split by tabs
# (the label, then each column's figure as filed: "6,268", "(1,234)",
# "—"), a blank line after each table. The ground the statement specs read
# (tables.pl prints it). Promoted to Rust as lib's equities::html::tables;
# the perl crate's test holds the two to the same bytes on every cached
# filing.
use strict;
use warnings;

# text(HTML): the tables, as above.
sub text {
    my ($html) = @_;
    my $out = '';
    $html =~ s/\r//g;
    while ($html =~ m{<table\b[^>]*>(.*?)</table>}gsi) {
        my $table = $1;
        my $printed = 0;
        while ($table =~ m{<tr\b[^>]*>(.*?)</tr>}gsi) {
            my $row = $1;
            my @cells;
            while ($row =~ m{<t[dh]\b[^>]*>(.*?)</t[dh]>}gsi) {
                my $c = $1;
                $c =~ s/<[^>]+>//g;
                $c =~ s/&#160;|&nbsp;|&#xa0;|\xc2\xa0/ /gi;
                $c =~ s/&#8217;|&#x2019;|\xe2\x80\x99/'/gi;
                $c =~ s/&#8212;|&#x2014;|\xe2\x80\x94/—/gi;
                # Windows-1252's codes, as older filings write them.
                $c =~ s/&#(39|039|145|146|8216);/'/g; $c =~ s/&#(147|148|8220|8221);/"/g;
                $c =~ s/&#150;|&#8211;/–/g; $c =~ s/&#151;/—/g;
                $c =~ s/&amp;/&/g;
                $c =~ s/\s+/ /g; $c =~ s/^ | $//g;
                next if $c eq '' || $c eq '$' || $c eq ')' || $c eq '%';
                push @cells, $c;
            }
            next unless @cells;
            # A parenthesis split from its number: "(1,234" then ")" → "(1,234)".
            @cells = map { my $cell = $_; $cell =~ /^\([\d,.]+$/ ? "$cell)" : $cell } @cells;
            # A label's footnote marks ("Total inventories (1)") aren't its name.
            $cells[0] =~ s/(\s*\(\d\))+$// if @cells > 1;
            $out .= join("\t", @cells) . "\n";
            $printed++;
        }
        $out .= "\n" if $printed;
    }
    return $out;
}

1;

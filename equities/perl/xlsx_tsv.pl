#!/usr/bin/perl
# xlsx_tsv.pl FILE.xlsx [SHEET]: a workbook's sheet (1 by default) as
# tab-separated text on standard output, by unzip and the XML alone: shared
# strings, inline strings and numbers, cells placed by their column letters.
use strict;
use warnings;

my $file = shift // die("usage: xlsx_tsv.pl FILE.xlsx [SHEET]\n");
my $sheet = shift // 1;
sub part { my ($p) = @_; open my $fh, '-|', 'unzip', '-p', $file, $p or die; local $/; my $x = <$fh>; close $fh; return $x // '' }
sub unxml { my ($s) = @_; $s =~ s/&lt;/</g; $s =~ s/&gt;/>/g; $s =~ s/&quot;/"/g; $s =~ s/&apos;/'/g; $s =~ s/&#(\d+);/chr $1/ge; $s =~ s/&amp;/&/g; $s =~ s/[\t\r\n]+/ /g; return $s }

my @shared;
for my $si (part('xl/sharedStrings.xml') =~ m{<si>(.*?)</si>}gs) {
    push @shared, unxml(join '', $si =~ m{<t[^>]*>(.*?)</t>}gs);
}
sub column { my $n = 0; $n = $n * 26 + ord($_) - 64 for split //, $_[0]; return $n - 1 }

binmode STDOUT, ':utf8';
for my $row (part("xl/worksheets/sheet$sheet.xml") =~ m{<row[^>]*>(.*?)</row>}gs) {
    my @out;
    while ($row =~ m{<c r="([A-Z]+)\d+"([^>]*?)(?:/>|>(.*?)</c>)}gs) {
        my ($col, $attrs, $body) = ($1, $2, $3 // '');
        my $v;
        if ($attrs =~ /t="s"/) { ($v) = $body =~ m{<v>(.*?)</v>}s; $v = defined $v ? $shared[$v] : '' }
        elsif ($attrs =~ /t="inlineStr"/) { $v = unxml(join '', $body =~ m{<t[^>]*>(.*?)</t>}gs) }
        else { ($v) = $body =~ m{<v>(.*?)</v>}s; $v = defined $v ? unxml($v) : '' }
        $out[column($col)] = $v;
    }
    print join("\t", map { $_ // '' } @out), "\n";
}

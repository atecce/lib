#!/usr/bin/perl
# model_sales_rs.pl TICKER=CIK...: units sold, delivered or produced by
# nameplate (src/nameplates.txt) as the makers' filings state them, for
# src/sources/model_sales_filed.rs (equities::sources::model_sales):
#
#   Ford   its quarterly US sales release (an 8-K exhibit,
#          exhibit99q<Q><YYYY>salesrele.htm): a sentence naming one
#          nameplate and one count ("Transit sales totaled 152,738 vans in
#          2024"), its scope read from the sentence: the quarter, the year
#          to date ("through September", "first half"), the year, a month
#   Tesla  its production and deliveries table (an 8-K exhibit): rows
#          "Model 3/Y deliveries" and "Other models production" under the
#          quarters' header ("Q3-2026"), each quarter a row
#
# A sentence naming two nameplates, or none, or a count that's a share or
# a percentage, is left out. Its words are kept (said).
use strict;
use warnings;
use utf8;
use File::Basename qw(dirname);
binmode STDOUT, ':utf8';

my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
my %names;   # ticker => [[name, qr]]
open my $np, '<:utf8', dirname(__FILE__) . '/../src/nameplates.txt' or die $!;
while (<$np>) { chomp; next if /^#/ || !/\S/; my ($t, $n, $re) = split /\t/; push @{ $names{$t} }, [$n, qr/\b(?:$re)\b/] }

sub text_of {
    my ($file) = @_;
    open my $fh, '<', $file or return ''; local $/; my $h = <$fh>;
    $h =~ s/<[^>]*>/ /g; $h =~ s/&nbsp;|&#160;/ /g; $h =~ s/&#8217;|&rsquo;/'/g; $h =~ s/&amp;/&/g; $h =~ s/&#\d+;/ /g; $h =~ s/\s+/ /g;
    return $h;
}
sub rs { my $s = shift; $s =~ s/\\/\\\\/g; $s =~ s/"/\\"/g; return "\"$s\"" }
my %month = (January => 1, February => 2, March => 3, April => 4, May => 5, June => 6, July => 7, August => 8, September => 9, October => 10, November => 11, December => 12);

my @out;
for my $arg (@ARGV) {
    my ($ticker, $cik) = split /=/, $arg;
    for my $dir (sort glob "$cache/$cik/*/") {
        (my $acc = $dir) =~ s{.*/(\d+)/$}{$1};
        my ($filed) = (-e "$dir/index.htm" ? text_of("$dir/index.htm") : '') =~ /Filing Date (\d{4}-\d{2}-\d{2})/;
        next unless $filed;
        for my $file (sort glob "$dir*.htm") {
            next if $file =~ /index\.htm$/;
            my $t = text_of($file);
            if ($ticker eq 'TSLA' && $t =~ /Model 3\/Y deliveries/) {
                # The quarters' header, then each row's figures in its order.
                # The header is the last five quarters named before the
                # table's first row (a quarter named earlier isn't it).
                my $at = index($t, 'Model 3/Y production'); $at = index($t, 'Model 3/Y deliveries') if $at < 0;
                my @q = substr($t, 0, $at) =~ /\bQ([1-4])-(\d{4})\b/g; my @quarters;
                push @quarters, [$q[2 * $_ + 1], $q[2 * $_]] for 0 .. @q / 2 - 1;
                @quarters = @quarters[-5 .. -1] if @quarters > 5;
                for my $row (['Model 3/Y', 'production'], ['Model 3/Y', 'deliveries'], ['Other models', 'production'], ['Other models', 'deliveries']) {
                    my ($name, $what) = @$row;
                    next unless $t =~ /\Q$name\E $what ((?:\(?[\d,]+\)? ?){5})/;
                    my @v = map { s/,//gr } grep { /\d/ } split / /, $1;
                    for my $i (0 .. $#v) {
                        next unless $quarters[$i];
                        push @out, [$ticker, $filed, $acc, $quarters[$i][0], $quarters[$i][1], $name, $what eq 'deliveries' ? 'delivered' : 'produced', 'quarter', $v[$i], "$name $what, Q$quarters[$i][1] $quarters[$i][0]"];
                    }
                }
                last;
            }
            if ($ticker eq 'F' && $file =~ /exhibit99q([1-4])(\d{4})salesrele/) {
                my ($q, $y) = ($1, $2);
                for my $s (split /(?<=[.!?])\s+(?=[A-Z0-9"“])/, $t) {
                    next if length $s > 400 || $s !~ /\bsales?\b|\bsold\b/;
                    my @named = grep { $s =~ $_->[1] } @{ $names{F} };
                    # One nameplate (a longer one's words in a shorter's are
                    # the longer's: "F-150 Hybrid" isn't also F-Series).
                    my %seen; @named = grep { !$seen{$_->[0]}++ } @named;
                    @named = grep { my $n = $_->[0]; !grep { $_->[0] ne $n && index($_->[0], $n) >= 0 } @named } @named;
                    next unless @named == 1;
                    my @counts = grep { !/%/ } $s =~ /\b(\d{1,3}(?:,\d{3})+)(?!\s*(?:%|percent))\b/g;
                    next unless @counts == 1;
                    # The nameplate near its count (a run-on's far figure is
                    # another thing's: subscriptions, hours).
                    my ($np, $cp) = ($s =~ $named[0][1] ? $-[0] : 0, index($s, $counts[0]));
                    next if abs($cp - $np) > 140;
                    next if substr($s, $cp, 60) =~ /^[\d,]+\s+(?:active|subscri|hours|miles|customers|dealers|employees)/i;
                    (my $units = $counts[0]) =~ s/,//g;
                    my $scope = $s =~ /\b(for the year|full-year|annual(?! ?ized))\b/i ? 'year'
                              : $s =~ /\b(through (?:\w+)|year[- ]to[- ]date|YTD|first half|first six months|first nine months|begins? the year|to begin the year)\b/i ? 'year to date'
                              : $s =~ /\bin (?:January|February|March|April|May|June|July|August|September|October|November|December)\b(?! \d)/ ? 'month'
                              : $s =~ /\b(?:Q[1-4]|quarter|quarterly)\b/i ? 'quarter'
                              : $s =~ /\bin 20\d\d\b/ ? 'year'
                              : $s =~ /\b(January|February|March|April|May|June|July|August|September|October|November|December)\b(?! \d)/ ? 'month'
                              : 'unstated';
                    my $what = $s =~ /\bproduc(?:ed|tion)\b/i ? 'produced' : 'sold';
                    push @out, [$ticker, $filed, $acc, $y, $q, $named[0][0], $what, $scope, $units, $s];
                }
            }
        }
    }
}

# GM: its U.S. deliveries table by model, a PDF a quarter (perl/
# fetch_gm_deliveries.sh; its text by perl/pdftext.swift, kept beside it as
# .txt): each row the quarter, the same quarter a year before, and both
# years to date. Brand totals ("Buick Total*", "TOTAL Silverado") left out.
my $gm = $ENV{GM_CACHE} // "$ENV{HOME}/optimates/data/gm/cache";
for my $pdf (sort glob "$gm/GM-Deliveries-Q*.pdf") {
    my ($q, $y) = $pdf =~ /Q([1-4])-(\d{4})\.pdf$/ or next;
    (my $txt = $pdf) =~ s/\.pdf$/.txt/;
    unless (-s $txt) { my $t = `swift @{[dirname(__FILE__)]}/pdftext.swift '$pdf' 2>/dev/null`; open my $o, '>:utf8', $txt or die; print $o $t; close $o }
    open my $fh, '<:utf8', $txt or die; my @lines = <$fh>; close $fh;
    my $n = qr/(-|[\d,]+)/; my $p = qr/(?:-?[\d.]+|\*+\.\*|-)/;
    for (@lines) {
        chomp;
        next unless /^(.+?) $n $n $p $n $n $p$/;
        my ($name, $now, $ago, $ytd) = ($1, $2, $3, $4);
        next if $name =~ /\bTotal\b|^TOTAL\b/i;
        $name =~ s/\*+$//; $name =~ s/\s+$//;
        my $u = sub { my $x = shift; $x eq '-' ? undef : $x =~ s/,//gr };
        my $said = "$_ (GM U.S. deliveries, Q$q $y)";
        push @out, ['GM', sprintf('%04d-%02d-01', $y + ($q == 4), $q == 4 ? 1 : 3 * $q + 1), "GM-Deliveries-Q$q-$y", $y, $q, $name, 'delivered', 'quarter', $u->($now), $said] if defined $u->($now);
        push @out, ['GM', sprintf('%04d-%02d-01', $y + ($q == 4), $q == 4 ? 1 : 3 * $q + 1), "GM-Deliveries-Q$q-$y", $y - 1, $q, $name, 'delivered', 'quarter', $u->($ago), $said] if defined $u->($ago);
        push @out, ['GM', sprintf('%04d-%02d-01', $y + ($q == 4), $q == 4 ? 1 : 3 * $q + 1), "GM-Deliveries-Q$q-$y", $y, $q, $name, 'delivered', 'year to date', $u->($ytd), $said] if defined $u->($ytd);
    }
}

my %dup;
print "//! Generated by perl/model_sales_rs.pl from the makers' filings: do not edit.\n";
print "use super::model_sales::Sold;\nuse chrono::NaiveDate;\n\nconst fn d(y: i32, m: u32, dd: u32) -> NaiveDate { match NaiveDate::from_ymd_opt(y, m, dd) { Some(x) => x, None => panic!() } }\n\n";
print "pub static SOLD: &[Sold] = &[\n";
for my $r (sort { $a->[1] cmp $b->[1] || $a->[5] cmp $b->[5] } @out) {
    my ($t, $filed, $acc, $y, $q, $name, $what, $scope, $units, $said) = @$r;
    next if $dup{"$t $y $q $name $what $scope $units"}++;
    my ($fy, $fm, $fd) = split /-/, $filed;
    printf "    Sold { ticker: %s, filed: d(%d, %d, %d), accession: %s, year: %d, quarter: %d, nameplate: %s, measure: %s, scope: %s, units: %d, said: %s },\n",
        rs($t), $fy, $fm, $fd, rs($acc), $y, $q, rs($name), rs($what), rs($scope), $units, rs($said);
}
print "];\n";

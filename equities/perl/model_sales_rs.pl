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
#   Toyota, Honda, Stellantis, Ferrari, VinFast (6-Ks), Rivian, Lucid
#          (8-Ks), Polestar (6-Ks): each one's sub below says what it
#          reads; a row's region is the maker's ("North America", "EMEA")
#          or "global", Ford's and GM's "US"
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
# The file is sorted by name; tried the longer first ("F-150 Lightning"
# before "F-Series"), so its order doesn't matter.
@$_ = sort { length($b->[0]) <=> length($a->[0]) || $a->[0] cmp $b->[0] } @$_ for values %names;

sub text_of {
    my ($file) = @_;
    open my $fh, '<', $file or return ''; local $/; my $h = <$fh>;
    $h =~ s/<[^>]*>/ /g; $h =~ s/&nbsp;|&#160;/ /g; $h =~ s/&#8217;|&rsquo;/'/g; $h =~ s/&amp;/&/g;
    # A bullet ("&middot;") ends a point as a full stop would.
    $h =~ s/&middot;|&#183;|&bull;|&#8226;/. /g; $h =~ s/&ndash;|&mdash;/-/g;
    $h =~ s/&#\d+;/ /g; $h =~ s/\s+/ /g;
    return $h;
}
sub rs { my $s = shift; $s =~ s/\\/\\\\/g; $s =~ s/"/\\"/g; return "\"$s\"" }
my %month = (January => 1, February => 2, March => 3, April => 4, May => 5, June => 6, July => 7, August => 8, September => 9, October => 10, November => 11, December => 12);

my @out;
my %ordinal = (first => 1, second => 2, third => 3, fourth => 4);
sub num { my $x = shift; my $neg = $x =~ /^\(.*\)$/; $x =~ s/[(),\s]//g; return $neg ? -$x : $x }
sub quarter_of { my $m = $month{$_[0]} // $_[0]; return int(($m - 1) / 3) + 1 }
# The quarter just ended when a filing is made: a production and
# deliveries release comes in the days after its quarter.
sub quarter_before {
    my ($filed) = @_; my ($y, $m) = split /-/, $filed;
    my $q = int(($m - 1) / 3);   # the quarter before this month's
    return $q == 0 ? ($y - 1, 4) : ($y, $q);
}

# Toyota: its results presentation's retail block, "Toyota and Lexus
# Vehicle Sales" and its powertrains (HEV, PHEV, BEV, FCEV), the year
# before and now, in thousands, worldwide. Its fiscal year starts in
# April: an August report is the quarter to June; November's the six
# months to September, February's the nine to December, May's the year to
# March.
sub toyota {
    my ($t, $filed, $acc) = @_;
    my $at = index($t, 'Toyota and Lexus Vehicle Sales'); return () if $at < 0;
    my $block = substr($t, $at, 600);
    return () unless $block =~ /Total Retail Vehicle Sales/;
    my ($fy, $fm) = split /-/, $filed;
    my ($y, $q, $scope) = $fm == 8 ? ($fy, 2, 'quarter') : $fm == 11 ? ($fy, 3, 'fiscal year to date') : $fm == 2 ? ($fy - 1, 4, 'fiscal year to date') : $fm == 5 ? ($fy, 1, 'fiscal year') : return ();
    my @out;
    for my $row (['Toyota and Lexus', qr/Toyota and Lexus Vehicle Sales/], ['Electrified (Toyota and Lexus)', qr/Electrified Vehicle \[%\]/], ['HEV', qr/\bHEV\b/], ['PHEV', qr/\bPHEV\b/], ['BEV', qr/\bBEV\b/], ['FCEV', qr/\bFCEV\b/], ['Total retail (Toyota group)', qr/Total Retail Vehicle Sales/]) {
        my ($name, $re) = @$row;
        next unless $block =~ $re;
        my @v;
        for my $tok (split / /, substr($block, $+[0])) {
            next if $tok eq '' || $tok =~ /^\[.*\]$/ || $tok eq '*';
            last unless $tok =~ /^[\d,]+$/;
            push @v, $tok =~ s/,//gr;
            last if @v == 2;
        }
        next unless @v == 2;
        my $said = "$name $v[0] $v[1] (thousands of vehicles, retail; Toyota's results presentation)";
        push @out, ['TM', $filed, $acc, $y - 1, $q, $name, 'retail sold', $scope, $v[0] * 1000, $said, 'global'], ['TM', $filed, $acc, $y, $q, $name, 'retail sold', $scope, $v[1] * 1000, $said, 'global'];
    }
    return @out;
}

# Honda: its automobile business's unit sales by region, Honda Group's
# (with its equity-method affiliates, as in China) and consolidated, in
# thousands, for the three, six or nine months or the year (to March: its
# fiscal year starts in April).
sub honda {
    my ($t, $filed, $acc) = @_;
    my @out;
    while ($t =~ /Automobile Business For the (three|six|nine|twelve) months ended (\w+) (\d+), (\d{4}) and (\d{4}) Units \(thousands\)(.{0,900})/g) {
        my ($span, $mon, $y0, $y1, $rest) = ($1, $2, $4, $5, $6);
        next unless exists $month{$mon};
        (my $tab = $rest) =~ s/\(\s*([\d.,]+)\s*\)/-$1/g;
        my $q = quarter_of($mon);
        my $scope = $span eq 'three' ? 'quarter' : $span eq 'twelve' ? 'fiscal year' : 'fiscal year to date';
        my $nv = qr/(-?[\d,]+)/; my $pv = qr/(-?[\d.]+)/;
        for my $region ('Automobile Business', 'Japan', 'North America', 'Europe', 'Asia', 'Other Regions') {
            next unless $tab =~ /\b\Q$region\E $nv $nv $nv $pv $nv $nv $nv $pv/;
            my ($g0, $g1, $c0, $c1) = map { s/,//gr } ($1, $2, $5, $6);
            my $r = $region eq 'Automobile Business' ? 'global' : $region;
            my $said = "$region $1 $2 ($3) group, $5 $6 consolidated (thousands of units, Honda's automobile business, $span months ended $mon)";
            push @out, ['HMC', $filed, $acc, $y0, $q, 'Automobiles (Honda Group)', 'sold', $scope, $g0 * 1000, $said, $r],
                       ['HMC', $filed, $acc, $y1, $q, 'Automobiles (Honda Group)', 'sold', $scope, $g1 * 1000, $said, $r],
                       ['HMC', $filed, $acc, $y0, $q, 'Automobiles (consolidated)', 'sold', $scope, $c0 * 1000, $said, $r],
                       ['HMC', $filed, $acc, $y1, $q, 'Automobiles (consolidated)', 'sold', $scope, $c1 * 1000, $said, $r];
        }
    }
    return @out;
}

# Stellantis: its interim reports' segment table, consolidated shipments
# by region (the last two figures of each row, after net revenues and
# adjusted operating income), in thousands; Maserati a brand of its own.
sub stellantis {
    my ($t, $filed, $acc) = @_;
    my @out;
    while ($t =~ /Consolidated Shipments (Three|Six|Nine|Twelve) months ended (\w+) (\d+),(?: \d{4})? \( million, except shipments which are in thousands of units\) (\d{4}) (\d{4}) \d{4} \d{4} \d{4} \d{4} (.{0,800})/gi) {
        my ($span, $mon, $y1, $y0, $tab) = (lc $1, $2, $4, $5, $6);
        next unless exists $month{$mon};
        $tab =~ s/\(\s*([\d.,]+)\s*\)/-$1/g;
        $tab =~ s/\s*\(\d\)//g;
        my $q = quarter_of($mon);
        my $scope = $span eq 'three' ? 'quarter' : $span eq 'twelve' ? 'year' : 'year to date';
        my $v = qr/(-?[\d.,]+)/;
        my %done;
        for my $region ('North America', 'Enlarged Europe', 'Middle East Africa', 'South America', 'China and India Asia Pacific', 'Asia Pacific', 'Maserati', 'Total') {
            next if $region eq 'Asia Pacific' && $done{'China and India Asia Pacific'};
            my $re = $region eq 'Total' ? qr/\bTotal(?! Segments) $v $v $v $v $v $v/ : qr/\b\Q$region\E $v $v $v $v $v $v/;
            next unless $tab =~ $re;
            my ($s1, $s0) = ($5, $6);
            $done{$region}++;
            my ($name, $r) = $region eq 'Maserati' ? ('Maserati', 'global') : $region eq 'Total' ? ('Vehicles', 'global') : ('Vehicles', $region);
            my $said = "$region shipments $s1 $s0 (thousands of units, Stellantis's consolidated shipments, $span months ended $mon)";
            push @out, ['STLA', $filed, $acc, $y1, $q, $name, 'shipped', $scope, int(num($s1) * 1000 + 0.5), $said, $r],
                       ['STLA', $filed, $acc, $y0, $q, $name, 'shipped', $scope, int(num($s0) * 1000 + 0.5), $said, $r];
        }
    }
    return @out;
}

# Ferrari: its results release's shipments by region, units: the quarter
# (the figures before each region, where a longer period's follow it) and
# the six, nine or twelve months, this year and the year before.
sub ferrari {
    my ($t, $filed, $acc) = @_;
    my @out;
    while ($t =~ /Shipments For the (three|six|nine|twelve) months ended(.{0,200}?)((?:[\d,()%-]+ ){0,6}EMEA .{0,420}?Total Shipments(?: \(?[\d,]+\)?| -){3})/g) {
        my ($span, $head, $tab) = ($1, $2, $3);
        my ($mon, $y1, $y0) = $head =~ /(\w+) \d+, (\d{4}) (\d{4})/ or next;
        next unless exists $month{$mon};
        my $q = quarter_of($mon);
        # Percentages, footnote marks and the regions' names out: the
        # figures in their groups of three (this year, last, the change).
        $tab =~ s/\(?\s*-?[\d.]+\s*%\s*\)?/ /g;
        $tab =~ s/(Americas|Taiwan|APAC|EMEA)\s*\(\s*\d+\s*\)/$1/g;
        my @regions = ('EMEA', 'Americas', 'Mainland China, Hong Kong and Taiwan', 'Rest of APAC', 'Total Shipments');
        my $i = 0; $tab =~ s/\Q$_\E/" \@" . $i++ . " "/e for @regions;
        my @tok = grep { length } split /\s+/, $tab;
        my (@groups, @cur);
        for my $tok (@tok) {
            if ($tok =~ /^\@(\d)$/) { push @groups, [@cur] if @cur; @cur = (); push @groups, $1; next }
            next unless $tok =~ /^\(?[\d,]+\)?$|^-$/;
            push @cur, $tok eq '-' ? 0 : num($tok);
            if (@cur == 3) { push @groups, [@cur]; @cur = () }
        }
        push @groups, [@cur] if @cur;
        my $long = $span ne 'three';
        my $scope = $span eq 'three' ? 'quarter' : $span eq 'twelve' ? 'year' : 'year to date';
        for my $k (0 .. $#groups) {
            next if ref $groups[$k];
            my $r = $regions[$groups[$k]] eq 'Total Shipments' ? 'global' : $regions[$groups[$k]];
            my $after = ref $groups[$k + 1] ? $groups[$k + 1] : undef;
            my $before = $k > 0 && ref $groups[$k - 1] ? $groups[$k - 1] : undef;
            my @rows;
            if ($long) { push @rows, [$before, 'quarter'] if $before; push @rows, [$after, $scope] if $after }
            else { push @rows, [$after, 'quarter'] if $after }
            for my $row (@rows) {
                my ($g, $sc) = @$row;
                next unless @$g >= 2;
                my $said = "$regions[$groups[$k]] shipments $g->[0] ($y1), $g->[1] ($y0), the " . ($sc eq 'quarter' ? 'quarter' : "$span months") . " ended $mon (units, Ferrari's results)";
                push @out, ['RACE', $filed, $acc, $y1, $q, 'Cars', 'shipped', $sc, $g->[0], $said, $r], ['RACE', $filed, $acc, $y0, $q, 'Cars', 'shipped', $sc, $g->[1], $said, $r];
            }
        }
    }
    return @out;
}

# VinFast: its operating highlights, EV and e-scooter (and e-bike)
# deliveries for three quarters named in the header ("3Q2026 2Q2026
# 3Q2025").
sub vinfast {
    my ($t, $filed, $acc) = @_;
    my $c = qr/(\d{1,3}(?:,\d{3})+|\d{1,3})/;
    return () unless $t =~ /Operating Highlights for the .{0,60}?\b(\d)Q(\d{4}) (\d)Q(\d{4}) (\d)Q(\d{4}) EV Deliveries\s*(?:\(\s*1\s*\)|1)?\s*(\d{1,3}(?:,\d{3})+) (\d{1,3}(?:,\d{3})+) (\d{1,3}(?:,\d{3})+)(?: E-scooters?(?: & E-bikes?)? Deliveries (?:\(\s*\d\s*\)\s*)?(\d{1,3}(?:,\d{3})+) (\d{1,3}(?:,\d{3})+) (\d{1,3}(?:,\d{3})+))?/;
    my @q = ([$2, $1], [$4, $3], [$6, $5]);
    my @ev = map { s/,//gr } ($7, $8, $9);
    my @sc = map { defined ? s/,//gr : undef } ($10, $11, $12);
    my @out;
    for my $i (0 .. 2) {
        push @out, ['VFS', $filed, $acc, $q[$i][0], $q[$i][1], 'EVs', 'delivered', 'quarter', $ev[$i], "EV deliveries, $q[$i][1]Q$q[$i][0]: $ev[$i] (VinFast's operating highlights)", 'global'];
        push @out, ['VFS', $filed, $acc, $q[$i][0], $q[$i][1], 'E-scooters and e-bikes', 'delivered', 'quarter', $sc[$i], "E-scooter and e-bike deliveries, $q[$i][1]Q$q[$i][0]: $sc[$i] (VinFast's operating highlights)", 'global'] if defined $sc[$i];
    }
    return @out;
}

# Rivian, Lucid: "produced N vehicles ... and delivered M vehicles during
# the same period" (a production and deliveries release: the quarter just
# ended) or "during the first quarter of 2024".
sub produced_delivered {
    my ($ticker, $t, $filed, $acc) = @_;
    my @out;
    # A footnote's number after a full stop still ends the sentence.
    for my $s (split /(?<=[.!?·])\s+(?:\d\s+)?(?=[A-Z])/, $t) {
        next if length $s > 400 || $s =~ /\bfull[- ]year basis\b|\b(?:six|nine) months ended\b|\bfirst half\b/i;
        # A quarter it's compared with isn't its own.
        (my $own = $s) =~ s/\b(?:from|compared (?:to|with)|versus|vs\.?|over) (?:the )?(?:(?:first|second|third|fourth) quarter of \d{4}|Q[1-4] \d{4})//g;
        # The quarter: stated ("the quarter ended March 31, 2025", "the first
        # quarter of 2024", "in Q3"), or the one just ended ("during this
        # period", "during the same period"); a quarter named without its
        # year only if it's the one just ended.
        my ($y, $q);
        my ($by, $bq) = quarter_before($filed);
        if ($own =~ /\bquarter ended (\w+) \d+, (\d{4})/ && exists $month{$1}) { ($y, $q) = ($2, quarter_of($1)) }
        elsif ($own =~ /\b(first|second|third|fourth) quarter of (\d{4})/) { ($y, $q) = ($2, $ordinal{$1}) }
        elsif ($own =~ /\b[Dd]uring Q([1-4]) (\d{4})\b/) { ($y, $q) = ($2, $1) }
        elsif ($own =~ /\b[Dd]uring (?:this|the same) period\b/) { ($y, $q) = ($by, $bq) }
        elsif ($own =~ /\bvehicles in Q([1-4])\b(?: (\d{4}))?/) { ($y, $q) = ($2 // $by, $1); next if !$2 && $q != $bq }
        else { next }
        # A figure tied to another span ("9,029 vehicles in 2024") isn't
        # the quarter's: the first after "produced" or "delivered", whole.
        my $n = qr/(\d{1,3}(?:,\d{3})*)(?![\d,])/;
        my $other = qr/(?: vehicles)? in (?:20\d\d|the full year|the first half)/;
        if (my ($p) = $own =~ /\b[Pp]roduced $n vehicles/) { push @out, [$ticker, $filed, $acc, $y, $q, 'Vehicles', 'produced', 'quarter', num($p), $s, 'global'] unless $own =~ /\b[Pp]roduced \Q$p\E$other/ }
        if (my ($d) = $own =~ /\b[Dd]elivered $n/) { push @out, [$ticker, $filed, $acc, $y, $q, 'Vehicles', 'delivered', 'quarter', num($d), $s, 'global'] unless $own =~ /\b[Dd]elivered \Q$d\E$other/ }
    }
    return @out;
}

# Polestar: its volume announcements, "delivered approximately N cars in
# the third quarter" or "retail sales totalled N cars in Q4 2024"
# (approximate where it says so: the words are kept).
sub polestar {
    my ($t, $filed, $acc) = @_;
    my @out;
    for my $s (split /(?<=[.!?])\s+(?=[A-Z])/, $t) {
        next if length $s > 400;
        my ($u, $y, $q, $what);
        if ($s =~ /\bdelivered (?:approximately |around )?([\d,]+) cars in the (first|second|third|fourth) quarter(?: of (\d{4}))?/) {
            ($u, $q, $y, $what) = (num($1), $ordinal{$2}, $3, 'delivered');
            unless ($y) { my ($by, $bq) = quarter_before($filed); next unless $bq == $q; $y = $by }
        } elsif ($s =~ /\b[Rr]etail sales\b/ && $s =~ /\b(\d{1,3}(?:,\d{3})+)(?: cars)? in Q([1-4])\b(?: (\d{4}))?/) {
            ($u, $q, $y, $what) = (num($1), $2, $3, 'retail sold');
            unless ($y) { my ($by, $bq) = quarter_before($filed); next unless $bq == $q; $y = $by }
        } elsif ($s =~ /\b[Rr]etail sales in Q([1-4]) (\d{4}) totall?ed (\d{1,3}(?:,\d{3})+) cars/) {
            ($u, $q, $y, $what) = (num($3), $1, $2, 'retail sold');
        } else { next }
        push @out, ['PSNY', $filed, $acc, $y, $q, 'Cars', $what, 'quarter', $u, $s, 'global'];
    }
    return @out;
}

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
                    # Its total's scope is the heading above it ("By the
                    # Numbers (Q2 2025)", "(2025)", "(Q2 / First Half 2026)"),
                    # which the sentences split off.
                    if ($named[0][0] eq 'Total') {
                        my $at = index($t, $s);
                        my ($head) = $at > 0 ? (substr($t, 0, $at) =~ /.*By the Numbers \(([^)]*)\)/s) : ();
                        $scope = !defined $head ? $scope
                               : $head =~ /half|nine months/i ? 'year to date'
                               : $head =~ /\bQ[1-4]\b|quarter/i ? 'quarter'
                               : $head =~ /^\s*20\d\d\s*$/ ? 'year'
                               : $scope;
                    }
                    my $what = $s =~ /\bproduc(?:ed|tion)\b/i ? 'produced' : 'sold';
                    push @out, [$ticker, $filed, $acc, $y, $q, $named[0][0], $what, $scope, $units, $s];
                }
            }
            push @out, toyota($t, $filed, $acc) if $ticker eq 'TM';
            push @out, honda($t, $filed, $acc) if $ticker eq 'HMC';
            push @out, stellantis($t, $filed, $acc) if $ticker eq 'STLA';
            push @out, ferrari($t, $filed, $acc) if $ticker eq 'RACE';
            push @out, vinfast($t, $filed, $acc) if $ticker eq 'VFS';
            push @out, produced_delivered($ticker, $t, $filed, $acc) if $ticker eq 'RIVN' || $ticker eq 'LCID';
            push @out, polestar($t, $filed, $acc) if $ticker eq 'PSNY';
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
    # The text kept beside the PDF, whole or not at all (renamed into place).
    unless (-s $txt) { my $t = `swift @{[dirname(__FILE__)]}/pdftext.swift '$pdf' 2>/dev/null`; open my $o, '>:utf8', "$txt.tmp.$$" or die; print $o $t; close $o or die; rename "$txt.tmp.$$", $txt or die }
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
    my ($t, $filed, $acc, $y, $q, $name, $what, $scope, $units, $said, $region) = @$r;
    # Ford's and GM's releases are of the US; Tesla's table worldwide.
    $region //= $t eq 'TSLA' ? 'global' : 'US';
    next if $dup{"$t $y $q $name $what $scope $region $units"}++;
    my ($fy, $fm, $fd) = split /-/, $filed;
    printf "    Sold { ticker: %s, filed: d(%d, %d, %d), accession: %s, year: %d, quarter: %d, nameplate: %s, measure: %s, scope: %s, region: %s, units: %d, said: %s },\n",
        rs($t), $fy, $fm, $fd, rs($acc), $y, $q, rs($name), rs($what), rs($scope), rs($region), $units, rs($said);
}
print "];\n";

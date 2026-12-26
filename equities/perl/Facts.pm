package Facts;
# A filing's facts as its report pages present them: every number on every
# R page (FilingSummary.xml's statements, notes and details; not a
# Parenthetical one), read by Elemental.pm, each with its element, its
# period, its value, its unit, its wording and its page. The pages name a
# fact's first dimension alone ("Operating segments | Power" links only
# the consolidation's axis), so each cell is found among the filing's own
# inline XBRL facts (its contexts carry every axis and member, its units
# the unit) by element, period and value; a cell not found there keeps
# what the page says. Served by glued ("facts"); the rows CloudKit's Fact
# records are made of (Mercury's cloudkit-facts).
use strict;
use warnings;
use File::Basename qw(basename dirname);
use Time::Local qw(timegm);
use Elemental;

# The axis whose members are a whole's parts by consolidation (operating
# segments, their eliminations): a qualifier of the other axes, kept apart.
our $CONSOLIDATION = 'srt:ConsolidationItemsAxis';

# "2026-06-30" as days since 1970-01-01.
sub epoch_day {
    my ($d) = @_;
    my ($y, $m, $dd) = split /-/, $d;
    return int(timegm(0, 0, 0, $dd, $m - 1, $y) / 86400);
}

# A filing's pages in FilingSummary.xml's order: [file, short name, category].
sub reports {
    my ($acc) = @_;
    open my $s, '<', "$acc/FilingSummary.xml" or return ();
    my $xml = do { local $/; <$s> };
    my @out;
    while ($xml =~ m{<Report\b[^>]*>(.*?)</Report>}gs) {
        my $r = $1;
        my ($file) = $r =~ m{<HtmlFileName>([^<]+)</HtmlFileName>} or next;
        my ($name) = $r =~ m{<ShortName>([^<]+)</ShortName>};
        my ($category) = $r =~ m{<MenuCategory>([^<]+)</MenuCategory>};
        ($name //= '') =~ s/&amp;/&/g;
        push @out, [$file, $name, $category // ''];
    }
    return @out;
}

# A number as inline XBRL prints it, by its format ("1,234", "—" for zero,
# "no"), as a number before its scale and sign.
sub ix_number {
    my ($text, $format) = @_;
    $text =~ s/<[^>]+>//g;
    $text =~ s/&#?\w+;/ /g;
    $format //= '';
    return 0 if $format =~ /fixed-zero|zerodash|numwordsen|fixedzero/ && $text !~ /\d/;
    if ($format =~ /numcommadecimal|num-comma-decimal/) { $text =~ s/[.\s]//g; $text =~ s/,/./ }
    else { $text =~ s/[,\s]//g }
    my ($n) = $text =~ /(\d+(?:\.\d+)?)/ or return 0;
    return $n;
}

# The inline XBRL document's facts: { "element|end" => [{element, start,
# end, value, unit, dims => [[axis, member]...]}...] }.
sub instance {
    my ($acc) = @_;
    my ($doc) = sort { -s $b <=> -s $a } grep { !/-ex\d/i && !/index\.htm$/ && basename($_) !~ /^R\d+\.htm$/ } glob "$acc/*.htm";
    return {} unless $doc;
    open my $h, '<', $doc or return {};
    my $x = do { local $/; <$h> };
    return {} unless $x =~ /<ix:nonFraction/;
    my (%context, %unit, %facts);
    while ($x =~ m{<xbrli:context\s+id="([^"]+)"\s*>(.*?)</xbrli:context>}gs) {
        my ($id, $b) = ($1, $2);
        my @dims;
        while ($b =~ m{<xbrldi:explicitMember\s+dimension="([^"]+)"\s*>\s*([^<\s]+)\s*<}g) { push @dims, [$1, $2] }
        while ($b =~ m{<xbrldi:typedMember\s+dimension="([^"]+)"\s*>(.*?)</xbrldi:typedMember>}gs) {
            my ($axis, $v) = ($1, $2);
            $v =~ s/<[^>]+>//g; $v =~ s/^\s+|\s+$//g;
            push @dims, [$axis, $v];
        }
        my ($start) = $b =~ m{<xbrli:startDate>\s*([\d-]+)};
        my ($end) = $b =~ m{<xbrli:(?:endDate|instant)>\s*([\d-]+)};
        $context{$id} = { start => $start // '', end => $end, dims => \@dims };
    }
    while ($x =~ m{<xbrli:unit\s+id="([^"]+)"\s*>(.*?)</xbrli:unit>}gs) {
        my ($id, $b) = ($1, $2);
        my @m = map { s/^[a-z0-9-]+://ir; } $b =~ m{<xbrli:measure>\s*([^<\s]+)\s*</xbrli:measure>}g;
        $unit{$id} = $b =~ /unitDenominator/ ? join('/', @m) : join('*', @m);
    }
    while ($x =~ m{<ix:nonFraction\b([^>]*?)(?:/>|>(.*?)</ix:nonFraction>)}gs) {
        my ($a, $text) = ($1, $2 // '');
        my %a = $a =~ /([\w:]+)="([^"]*)"/g;
        next if ($a{'xsi:nil'} // '') eq 'true';
        my $c = $context{$a{contextRef} // ''} or next;
        my $v = ix_number($text, $a{format}) * 10 ** ($a{scale} // 0);
        $v = -$v if ($a{sign} // '') eq '-';
        my $f = { element => $a{name}, start => $c->{start}, end => $c->{end}, value => $v,
                  unit => $unit{$a{unitRef} // ''} // '', dims => $c->{dims} };
        push @{$facts{"$a{name}|$c->{end}"}}, $f;
    }
    return \%facts;
}

# A period's months, from its first and last day (0 for an instant).
sub months {
    my ($start, $end) = @_;
    return 0 if ($start // '') eq '';
    return int((epoch_day($end) - epoch_day($start) + 1) / 30.4375 + 0.5);
}

# A period's first day, from its last and its months ("2026-06-30", 3:
# "2026-04-01"). A period ending mid-month (a stub after an acquisition)
# keeps its day, but no later than the month has ("2021-07-31", 1 month
# back from the 31st: "2021-06-30").
sub first_day {
    my ($end, $months) = @_;
    my ($y, $m, $d) = split /-/, $end;
    my @s = gmtime(timegm(0, 0, 0, $d, $m - 1, $y) + 86400);
    my ($sy, $sm) = ($s[5] + 1900, $s[4] + 1 - $months);
    while ($sm < 1) { $sm += 12; $sy-- }
    my $last = (gmtime(timegm(0, 0, 0, 1, $sm % 12, $sy + ($sm == 12)) - 86400))[3];
    return sprintf '%04d-%02d-%02d', $sy, $sm, $s[3] > $last ? $last : $s[3];
}

# The day before a period's first: its opening balance's instant.
sub opening {
    my ($end, $months) = @_;
    my ($y, $m, $d) = split /-/, first_day($end, $months);
    my @s = gmtime(timegm(0, 0, 0, $d, $m - 1, $y) - 86400);
    return sprintf '%04d-%02d-%02d', $s[5] + 1900, $s[4] + 1, $s[3];
}

# An element as the instance names it ("us-gaap:Revenues"), from the page's.
sub qualified { $_[0] =~ /:/ ? $_[0] : "us-gaap:$_[0]" }

# A member's name for comparing with a wording: "gev:PowerSegmentMember" as "power".
sub bare {
    my ($m) = @_;
    $m =~ s/^.*://; $m =~ s/(Segment)?Member$//;
    return lc($m =~ s/[^A-Za-z0-9]//gr);
}

# Whether a page's figure is the instance's value: the page rounds to its
# scale (millions, thousands), which a count or a per share figure doesn't
# share, and prints a negated label's value turned over.
sub same {
    my ($figure, $value) = @_;
    for my $s (1e9, 1e6, 1e3, 1) {
        my $tolerance = $s > 1 ? 0.51 * $s : 0.006 + 1e-9 * abs $value;
        return 1 if abs(abs($figure * $s) - abs $value) <= $tolerance;
    }
    return 0;
}

# The instance's fact a page's cell is: of those of its element, period
# and value, the one whose dimensions the page's header names (its link's
# axis and member, as many members as its wording has parts, its last
# part the member's name), not one already taken on this page.
# A balance in a column of months (goodwill in a "12 Months Ended" note,
# the changes in equity's balances) is the instant at the column's end, or
# at its opening (the day before its first).
sub find {
    my ($facts, $element, $months, $end, $figure, $header, $taken) = @_;
    my $q = qualified($element);
    my @c;
    for my $try ([$months, $end], [0, $end], $months ? [0, opening($end, $months)] : ()) {
        my ($m, $e) = @$try;
        @c = grep { months($_->{start}, $_->{end}) == $m && same($figure, $_->{value}) } @{$facts->{"$q|$e"} // []};
        last if @c;
    }
    return undef unless @c;
    my ($link, @parts) = ('');
    if ($header) {
        ($link = $header->{link}) =~ s/^([a-z0-9-]+)_/$1:/i;
        $link =~ s/=([a-z0-9-]+)_/=$1:/i;
        @parts = map { lc s/[^A-Za-z0-9]//gr } split /\s*\|\s*/, $header->{label};
    }
    my ($best, $score);
    for my $f (@c) {
        my @d = @{$f->{dims}};
        my $s = -10 * abs(@d - @parts);
        $s += 100 if $link ne '' && grep { "$_->[0]=$_->[1]" eq $link } @d;
        if (@parts && @d) {
            my $last = $parts[-1];
            $s += 5 if grep { my $b = bare($_->[1]); $b ne '' && ($last =~ /\Q$b\E/ || $b =~ /\Q$last\E/) } @d;
        }
        $s -= 50 if $taken->{$f};
        ($best, $score) = ($f, $s) if !defined $score || $s > $score;
    }
    return $best;
}

# The dimensions as Fact's fields: (axis, member, consolidation), the
# axes but the consolidation's sorted by name and joined by "|", the
# members alike; all empty for the whole company.
sub dimensions {
    my (@dims) = @_;
    my ($consolidation) = map { $_->[1] } grep { $_->[0] eq $CONSOLIDATION } @dims;
    my @rest = sort { $a->[0] cmp $b->[0] } grep { $_->[0] ne $CONSOLIDATION } @dims;
    return (join('|', map { $_->[0] } @rest), join('|', map { $_->[1] } @rest), $consolidation // '');
}

# A unit from a page's title where the instance has no fact: "USD ($)" as
# USD, a count's or a percentage's left to the element.
sub page_unit {
    my ($title, $element) = @_;
    return 'shares' if $element =~ /Shares|NumberOf/ && $element !~ /PerShare/;
    return 'pure' if $element =~ /Percent|Rate$/;
    my ($u) = $title =~ / - ([A-Z]{3}) \(/;
    return $element =~ /PerShare/ ? ($u // 'USD') . '/shares' : $u // '';
}

# A company's ticker by its CIK (the SEC's company_tickers.json beside the
# company's directory), or "".
my %ticker;
sub ticker {
    my ($dir) = @_;
    my $cik = basename($dir) + 0;
    unless (%ticker) {
        require JSON::PP;
        open my $h, '<', dirname($dir) . "/company_tickers.json" or return '';
        my $j = eval { JSON::PP::decode_json(do { local $/; <$h> }) } or return '';
        $ticker{$_->{cik_str}} //= $_->{ticker} for map { $j->{$_} } sort { $a <=> $b } keys %$j;
    }
    return $ticker{$cik} // '';
}

# A company's filings by accession, from its submissions: { accession =>
# [form, period end, filed] }.
sub submissions {
    my ($dir) = @_;
    require JSON::PP;
    my %by;
    for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
        open my $h, '<', $json or next;
        my $j = eval { JSON::PP::decode_json(do { local $/; <$h> }) } or next;
        my $r = $j->{filings}{recent} // $j;
        for my $i (0 .. $#{$r->{form} // []}) {
            (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
            $by{$acc} //= [$r->{form}[$i], $r->{reportDate}[$i] // '', $r->{filingDate}[$i] // ''];
        }
    }
    return \%by;
}

# One filing's facts: (rows, pages read, pages skipped, cells unplaced:
# figures the instance has no fact for at their column's period), each row [accession,
# form, period end, element, axis, member, start, end, months, value, unit,
# label, report, consolidation, filed, cik, ticker]. A fact on two pages
# (revenue on the income statement and in the segments' note) is the first
# page's. A page is skipped if it is a Parenthetical, or Elemental reads
# no dated columns or no figure on it (a policy's text, the changes in
# equity, whose columns are members and whose rows are periods).
sub filing {
    my ($dir, $acc, $submissions) = @_;
    my $path = "$dir/$acc";
    die "no filing $path\n" unless -f "$path/FilingSummary.xml";
    $submissions //= submissions($dir);
    my ($form, $period, $filed) = @{$submissions->{$acc} // ['', '', '']};
    $period ||= Elemental::cover_day($path) // '';
    my $cik = basename($dir) + 0;
    my $ticker = ticker($dir);
    my $facts = instance($path);
    my (@rows, %seen);
    my ($read, $skipped, $unplaced) = (0, 0, 0);
    for my $r (reports($path)) {
        my ($file, $name, $category) = @$r;
        if ($name =~ /parenthetical/i || !-f "$path/$file") { $skipped++; next }
        my $p = eval { Elemental::page("$path/$file") } or do { $skipped++; next };
        my @cols = @{$p->{columns}};
        my ($n, %taken) = (0);
        for my $row (@{$p->{rows}}) {
            my ($element, $label, $figures, undef, $header) = @$row;
            for my $c (0 .. $#cols) {
                my $figure = $figures->[$c] // next;
                my ($months, $end) = @{$cols[$c]};
                next unless defined $end;
                my $f = find($facts, $element, $months, $end, $figure, $header, \%taken);
                my ($start, $value, $unit, @dims);
                if ($f) {
                    $taken{$f} = 1;
                    ($start, $end, $value, $unit, @dims) = ($f->{start}, $f->{end}, $f->{value}, $f->{unit}, @{$f->{dims}});
                    $months = months($start, $end);
                } elsif (%$facts) {
                    # Not among the instance's facts (a row's period isn't
                    # its column's: a roll-forward's): left out, not misdated.
                    $unplaced++;
                    next;
                } else {
                    # No instance (a filing before inline XBRL): the page
                    # alone, its header's one axis and member, its columns'
                    # period, its figure at its scale.
                    $start = $months ? first_day($end, $months) : '';
                    my $dollars = Elemental::dollars($element) && $element !~ /Percent|NumberOf/i;
                    $value = $dollars ? $figure * $p->{scale} : $figure;
                    $unit = page_unit($p->{title}, $element);
                    if ($header && $header->{link} =~ /^([a-z0-9-]+)_(\w+Axis)=([a-z0-9-]+)_(\w+)$/i) {
                        @dims = (["$1:$2", "$3:$4"]);
                    }
                }
                my ($axis, $member, $consolidation) = dimensions(@dims);
                my $q = qualified($element);
                next if $seen{join '|', $q, $axis, $member, $consolidation, $start, $end, $unit}++;
                push @rows, [$acc, $form, $period, $q, $axis, $member, $start, $end, $months, $value, $unit,
                             $label, $name, $consolidation, $filed, $cik, $ticker];
                $n++;
            }
        }
        $n ? $read++ : $skipped++;
    }
    return (\@rows, $read, $skipped, $unplaced);
}

# A number as the rows print it: whole where it is, else as Perl prints it.
sub number {
    my ($v) = @_;
    return sprintf('%.0f', $v) if abs($v) >= 1 && $v == int $v;
    return $v + 0;
}

# The rows of one filing, or of each of a company's cached filings, as
# tab-separated lines; then "filings", "pages read", "pages skipped",
# "cells unplaced" and "facts", each "#name<TAB>N".
sub lines {
    my ($dir, $acc) = @_;
    $dir =~ s{/+$}{};
    die "no such directory: $dir\n" unless -d $dir;
    my $submissions = submissions($dir);
    my @accs = defined $acc && $acc ne '' ? ($acc =~ s/-//gr) : map { basename($_) } grep { -f "$_/FilingSummary.xml" } sort glob "$dir/*";
    my (@out, $read, $skipped, $unplaced, $facts);
    for my $a (@accs) {
        my ($rows, $r, $s, $u) = filing($dir, $a, $submissions);
        $read += $r; $skipped += $s; $unplaced += $u; $facts += @$rows;
        push @out, map {
            my @r = @$_;
            $r[9] = number($r[9]);
            join "\t", map { s/[\t\n]/ /gr } @r;
        } @$rows;
    }
    return (@out, "#filings\t" . scalar(@accs), "#pages read\t" . ($read // 0), "#pages skipped\t" . ($skipped // 0),
            "#cells unplaced\t" . ($unplaced // 0), "#facts\t" . ($facts // 0));
}

1;

#!/usr/bin/perl
# releases_rs.pl TICKER=CIK...: what companies' results releases state that
# their filings' XBRL doesn't carry, as Rust (src/sources/releases_filed.rs,
# on standard output): each results 8-K's (item 2.02) press releases, its
# EX-99 exhibits as its index types them, read as sentences; a sentence that
# names a measure (src/patterns.txt's active_power, contracted_power,
# run_rate, backlog, ai_revenue) and states a figure in its unit (power's
# megawatts, money_scaled's dollars) is kept, the figure nearest the
# measure's words, with the sentence as said. From the EDGAR cache
# (EDGAR_CACHE, by default ~/optimates's), as fetch_results_8ks.sh leaves it.
#
#   perl releases_rs.pl CRWV=1769628 IREN=1878848 AVGO=1730168 > ../src/sources/releases_filed.rs
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Patterns;

my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
@ARGV or die "usage: releases_rs.pl TICKER=CIK...\n";

# A measure: its words' pattern, the unit its figure is in.
my @measures = (
    [ActivePower => 'active_power', 'power'],
    [ContractedPower => 'contracted_power', 'power'],
    [RunRate => 'run_rate', 'money_scaled'],
    [Backlog => 'backlog', 'money_scaled'],
    [AiRevenue => 'ai_revenue', 'money_scaled'],
);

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

# Sentences: split at a block's end, and at a full stop before a capital.
sub sentences {
    my ($text) = @_;
    my @out;
    for my $block (split /\n+/, $text) {
        $block =~ s/\s+/ /g;
        $block =~ s/^\s+|\s+$//g;
        next if length $block < 20;
        # At a full stop (or one inside a closing quote) before a capital or
        # a quote, and at a bullet: a headline and its summary's points
        # apart, a quote apart from the outlook after it.
        for my $part (split /\s*[•◦▪]\s*/, $block) {
            push @out, grep { length > 15 } split /(?<=[.;])["”’]?\s+(?=["“A-Z])|(?<=[.;]["”’])\s+/, $part;
        }
    }
    return @out;
}

# A figure in its unit: megawatts, or dollars.
sub value_of {
    my ($kind, $n, $unit) = @_;
    $n =~ s/,//g;
    if ($kind eq 'power') { return $unit =~ /^g/i ? $n * 1000 : $n }
    return $n * ($unit =~ /^(b|bn|billion)$/i ? 1e9 : 1e6);
}

# A string as a Rust literal.
sub rs { my $s = shift; $s =~ s/(["\\])/\\$1/g; return qq("$s") }

my @out;
for my $arg (@ARGV) {
    my ($ticker, $cik) = $arg =~ /^([A-Z.]+)=(\d+)$/ or die "not TICKER=CIK: $arg\n";
    my $dir = "$cache/$cik";
    my @subs = grep { -e } ("$dir/submissions.json", glob("$dir/CIK*-submissions-*.json"));
    open my $list, '-|', $^X, "$FindBin::Bin/results_8ks.pl", @subs or die "results_8ks.pl: $!\n";
    my %seen;
    while (my $line = <$list>) {
        my ($filed, $acc) = split ' ', $line;
        (my $folder = $acc) =~ s/-//g;
        open my $ix, '<', "$dir/$folder/index.htm" or next;
        (my $index = do { local $/; <$ix> }) =~ s/\n//g;
        my @docs = do { my %u; grep { !$u{$_}++ } $index =~ m{href="[^"]*/([^"/]+\.htm)"[^<]*</a></td>\s*<td[^>]*>EX-99}g };
        for my $doc (@docs) {
            open my $h, '<:encoding(UTF-8)', "$dir/$folder/$doc" or next;
            my $text = text_of(do { local $/; <$h> });
            for my $s (sentences($text)) {
                for my $m (@measures) {
                    my ($measure, $words, $kind) = @$m;
                    my $w = Patterns::pattern($words);
                    next unless $s =~ $w;
                    my $at = $-[0];
                    # The figure right after the measure's words ("AI revenue
                    # of $8.4 billion"); else the first a change came to
                    # after them ("added 120 MW, bringing the total to 590
                    # MW": 590); else the figure nearest the words.
                    my $p = Patterns::pattern($kind);
                    my $total = Patterns::pattern('to_total');
                    my $words_end = $+[0];
                    my ($best, $dist, $came_to, $direct, @figures);
                    # Another measure's words (a sentence stating active
                    # and contracted power both).
                    my @others = map { Patterns::pattern($_->[1]) } grep { $_->[1] ne $words } @measures;
                    while ($s =~ /$p/g) {
                        my ($figure, $start) = ([$1, $2, $-[0], $+[0]], $-[0]);
                        push @figures, $figure;
                        my $before = substr($s, $start > 40 ? $start - 40 : 0, $start > 40 ? 40 : $start);
                        # A total this measure came to: after its words, no
                        # other measure's between.
                        my $between = $start > $at ? substr($s, $at, $start - $at) : undef;
                        if (!$came_to && defined $between && $before =~ $total && !grep { $between =~ $_ } @others) { $came_to = $figure }
                        if (!$direct && $start >= $words_end
                            && substr($s, $words_end, $start - $words_end) =~ /^\s*(?:of|was|were|is|reached|totaled|at|:|,)?\s*(?:approximately|about|over|more than|nearly|roughly)?\s*$/i) { $direct = $figure }
                        my $d = abs($start - $at);
                        ($best, $dist) = ($figure, $d) if !defined $dist || $d < $dist;
                    }
                    # The figure right after the words is a change where the
                    # next comes "to" it ("approximately 600 MW to 2.2 GW").
                    if ($direct) {
                        my ($i) = grep { $figures[$_] == $direct } 0 .. $#figures;
                        my $next = $figures[$i + 1];
                        $direct = $next if $next && substr($s, $direct->[3], $next->[2] - $direct->[3])
                            =~ /^\s*(?:of [a-z ]+)?\s*to\s+(?:reach\s+)?(?:(?:over|approximately|about|more than|nearly|roughly)\s+)?$/i;
                    }
                    $best = $direct // $came_to // $best;
                    next unless $best;
                    # Of the future where its words are near the figure (a
                    # quote's last clause can expect what its first didn't).
                    my ($from, $to) = ($at < $best->[2] ? $at : $best->[2], $best->[3]);
                    $from = $from > 60 ? $from - 60 : 0;
                    my $forward = substr($s, $from, $to - $from + 40) =~ Patterns::pattern('forward') ? 1 : 0;
                    my $v = value_of($kind, @$best);
                    next if $seen{"$acc $measure $v"}++;
                    (my $said = $s) =~ s/\s+/ /g;
                    $said = substr($said, 0, 297) . '...' if length $said > 300;
                    push @out, [$ticker, $filed, $acc, $doc, $measure, $kind eq 'power' ? 'Mw' : 'Usd', $v, $said, $forward];
                }
            }
        }
    }
    close $list;
}

print <<'HEAD';
//! What results releases state that filings' XBRL doesn't carry, read by
//! lib's perl/releases_rs.pl from the companies' results 8-Ks (item 2.02)
//! and their press releases: each sentence naming a measure with its
//! figure, as said. Generated: regenerate rather than edit.

use super::releases::{Measure, Stated, Unit};

const fn d(y: i32, m: u32, day: u32) -> chrono::NaiveDate {
    match chrono::NaiveDate::from_ymd_opt(y, m, day) { Some(x) => x, None => panic!("a date") }
}

pub static STATED: &[Stated] = &[
HEAD
binmode STDOUT, ':encoding(UTF-8)';
for my $r (sort { $a->[0] cmp $b->[0] || $a->[1] cmp $b->[1] } @out) {
    my ($t, $filed, $acc, $doc, $measure, $unit, $v, $said, $forward) = @$r;
    my ($y, $mo, $dd) = split /-/, $filed;
    printf "    Stated { ticker: %s, filed: d(%d, %d, %d), accession: %s, document: %s, measure: Measure::%s, unit: Unit::%s, value: %s, forward: %s, said: %s },\n",
           rs($t), $y, $mo, $dd, rs($acc), rs($doc), $measure, $unit, sprintf('%.1f', $v), ($forward ? 'true' : 'false'), rs($said);
}
print "];\n";

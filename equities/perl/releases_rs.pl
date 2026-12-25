#!/usr/bin/perl
# releases_rs.pl TICKER=CIK...: what companies' results releases state that
# their filings' XBRL doesn't carry, as Rust (src/sources/releases_filed.rs,
# on standard output): each results 8-K's (item 2.02) press releases, its
# EX-99 exhibits as its index types them, read as sentences; a sentence that
# names a measure (src/patterns/releases.txt's active_power, contracted_power,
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
use Sentences;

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

# Documents as text, text as sentences (Sentences.pm).
sub text_of { Sentences::text_of(@_) }
sub sentences { Sentences::sentences(@_) }

# A figure in its unit: megawatts, or dollars.
sub value_of {
    my ($kind, $n, $unit) = @_;
    $n =~ s/,//g;
    if ($kind eq 'power') { return $unit =~ /^g/i ? $n * 1000 : $n }
    return $n * ($unit =~ /^(b|bn|billion)$/i ? 1e9 : 1e6);
}

# The figure a mention of a measure (its words at AT to WORDS_END in the
# sentence S) states, in its unit (KIND's pattern): [number, unit, start,
# end], or undef. The figure right after the words ("AI revenue of $8.4
# billion"), unless a change comes "to" the next ("approximately 600 MW to
# 2.2 GW": 2.2); else the first total a change came to just after them
# ("added 120 MW, bringing the total to 590 MW": 590); else the nearest,
# where it's close (a figure further off is another measure's: "record
# revenue of $18.0 billion ... driven by AI semiconductor revenue").
sub figure_for {
    my ($s, $at, $words_end, $kind, $words) = @_;
    my $p = Patterns::pattern($kind);
    my $total = Patterns::pattern('to_total');
    # Another measure's words (a sentence stating active and contracted
    # power both).
    my @others = map { Patterns::pattern($_->[1]) } grep { $_->[1] ne $words } @measures;
    my ($best, $dist, $came_to, $direct, @figures);
    while ($s =~ /$p/g) {
        my ($figure, $start) = ([$1, $2, $-[0], $+[0]], $-[0]);
        push @figures, $figure;
        my $before = substr($s, $start > 40 ? $start - 40 : 0, $start > 40 ? 40 : $start);
        # A total this measure came to: after its words, close (a "to" far
        # down a sentence is another thing's), no other measure's between.
        my $between = $start > $at ? substr($s, $at, $start - $at) : undef;
        if (!$came_to && defined $between && length $between <= 100 && $before =~ $total && !grep { $between =~ $_ } @others) { $came_to = $figure }
        # Inside the words' match ("billing for 485 MW", the pattern taking
        # the figure's first digit): theirs.
        $direct //= $figure if $start >= $at && $start < $words_end;
        if (!$direct && $start >= $words_end
            && substr($s, $words_end, $start - $words_end) =~ /^\s*(?:of|was|were|is|reached|totaled|at|:|,)?\s*(?:approximately|about|over|more than|nearly|roughly)?\s*$/i) { $direct = $figure }
        # Close: after the words within 50 characters; before them only as
        # "1.9 GW of energized capacity" is (15).
        my ($d, $limit) = $start >= $words_end ? ($start - $words_end, 50) : ($at - $figure->[3], 15);
        ($best, $dist) = ($figure, $d) if $d >= 0 && $d <= $limit && (!defined $dist || $d < $dist);
    }
    if ($direct) {
        my ($i) = grep { $figures[$_] == $direct } 0 .. $#figures;
        my $next = $figures[$i + 1];
        $direct = $next if $next && substr($s, $direct->[3], $next->[2] - $direct->[3])
            =~ /^\s*(?:of [a-z ]+)?\s*to\s+(?:reach\s+)?(?:(?:over|approximately|about|more than|nearly|roughly)\s+)?$/i;
    }
    return $direct // $came_to // $best;
}

# A string as a Rust literal.
# The site a sentence's figure belongs to, if it's a site's and not the
# company's (src/patterns/releases.txt's site, site_heading): named in the
# sentence (a facility, a site code, a phase, a capitalized heading run
# in, a place's own power), else the heading it sits under where that
# names a place or a facility; undef for the company's own.
my %not_a_site = map { $_ => 1 } qw(Total Our We The Contracted Active Added Expanded Grew Billing Surpassed Broadened Continued With As
                                    Approximately Over More Company Current Currently Operational Energized Gross Net Combined Aggregate);
sub site_of {
    my ($s, $heading) = @_;
    if ($s =~ Patterns::pattern('site')) {
        (my $name = $1) =~ s/\s*:$//;
        $name =~ s/\s+(?:contracted|active|energi[sz]ed|operational)\s+(?:power|capacity)$//;
        return $name unless $not_a_site{$name};
    }
    return $heading if $heading ne '' && $heading =~ Patterns::pattern('site_heading');
    return undef;
}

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
            # Not a slide deck's run of text with no full stop in it (a
            # site's figures beside the company's, no sentence to say which).
            for my $pair (grep { length $_->[0] <= 500 } Sentences::sentences_with_headings($text)) {
                my ($s, $heading) = @$pair;
                my $site = site_of($s, $heading);
                for my $m (@measures) {
                    my ($measure, $words, $kind) = @$m;
                    my $w = Patterns::pattern($words);
                    # Each mention of the measure's words in turn, the first
                    # with a figure of its own ("AI semiconductor revenue
                    # increasing 74%" has none; "expect AI semiconductor
                    # revenue ... to $8.2 billion", further on, has).
                    my ($best, $at);
                    while ($s =~ /$w/g) {
                        ($at, my $words_end) = ($-[0], $+[0]);
                        $best = figure_for($s, $at, $words_end, $kind, $words) and last;
                    }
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
                    # A site's figure only for power: a site's megawatts
                    # beside the company's; money stated by site isn't read.
                    push @out, [$ticker, $filed, $acc, $doc, $measure, $kind eq 'power' ? 'Mw' : 'Usd', $v, $said, $forward, $kind eq 'power' ? $site : undef];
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
    my ($t, $filed, $acc, $doc, $measure, $unit, $v, $said, $forward, $site) = @$r;
    my ($y, $mo, $dd) = split /-/, $filed;
    printf "    Stated { ticker: %s, filed: d(%d, %d, %d), accession: %s, document: %s, measure: Measure::%s, unit: Unit::%s, value: %s, forward: %s, site: %s, said: %s },\n",
           rs($t), $y, $mo, $dd, rs($acc), rs($doc), $measure, $unit, sprintf('%.1f', $v), ($forward ? 'true' : 'false'),
           (defined $site ? 'Some(' . rs($site) . ')' : 'None'), rs($said);
}
print "];\n";

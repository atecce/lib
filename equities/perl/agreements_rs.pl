#!/usr/bin/perl
# agreements_rs.pl TICKER=CIK...: the commitments companies announce, as
# Rust (src/sources/agreements_filed.rs, on standard output). Each 8-K of
# items 1.01 (a material definitive agreement), 7.01 and 8.01 (what a
# company announces) filed since SINCE (2024-01-01), its own document and
# its EX-99 exhibits, read as sentences (Sentences.pm); a sentence naming a
# party (src/parties.txt) other than the filer, with an amount
# (src/patterns/releases.txt's money_scaled) and an agreement's words (agreement), is
# kept: the party, the amount nearest its name, whether it's said of the
# future (forward), the sentence as said. Which way the money goes is
# equities::commitments' to read, by the parties' roles.
#
#   ITEMS='1\.01|7\.01|8\.01' fetch_results_8ks.sh's cache (PRIMARY=1), then
#   perl agreements_rs.pl CRWV=1769628 ... > ../src/sources/agreements_filed.rs
use strict;
use warnings;
use utf8;
use FindBin;
use lib $FindBin::Bin;
use Patterns;
use Sentences;

my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
$ENV{ITEMS} //= '1\.01|7\.01|8\.01';
$ENV{SINCE} //= '2024-01-01';
@ARGV or die "usage: agreements_rs.pl TICKER=CIK...\n";

# The parties: name, role, and a pattern for its aliases, whole words.
my @parties;
open my $pf, '<:encoding(UTF-8)', "$FindBin::Bin/../src/parties.txt" or die "parties.txt: $!\n";
while (<$pf>) {
    chomp;
    next if /^#/ || !/\S/;
    my ($name, $role, $aliases) = split /\t/;
    push @parties, [$name, $role, qr/(?<![A-Za-z])(?:$aliases)(?![A-Za-z])/];
}
# Which party a filer is, by ticker.
my %filer = (CRWV => 'CoreWeave', IREN => 'IREN', AVGO => 'Broadcom', META => 'Meta', CORZ => 'Core Scientific', CIFR => 'Cipher',
             WULF => 'TeraWulf', APLD => 'Applied Digital', HUT => 'Hut 8', GLXY => 'Galaxy', RIOT => 'Riot', MARA => 'Marathon',
             CLSK => 'CleanSpark', EQIX => 'Equinix', DLR => 'Digital Realty', NVDA => 'NVIDIA', MSFT => 'Microsoft', AMZN => 'Amazon',
             GOOGL => 'Google', ORCL => 'Oracle', MU => 'Micron', AMD => 'AMD', SPCX => 'xAI', NBIS => 'Nebius',
             CEG => 'Constellation', VST => 'Vistra', TLN => 'Talen', GEV => 'GE Vernova', BE => 'Bloom Energy', VRT => 'Vertiv', ETN => 'Eaton');

sub value_of { my ($n, $unit) = @_; $n =~ s/,//g; return $n * ($unit =~ /^(b|bn|billion)$/i ? 1e9 : 1e6) }
sub rs { my $s = shift; $s =~ s/(["\\])/\\$1/g; return qq("$s") }

my $money = Patterns::pattern('money_scaled');
my $agreement = Patterns::pattern('agreement');
my $forward = Patterns::pattern('forward');
my $not_commitment = Patterns::pattern('not_commitment');
my $guarantee = Patterns::pattern('guarantee');
my $first_person = Patterns::pattern('first_person');
my $headline = Patterns::pattern('headline');
my $option_value = Patterns::pattern('option_value');
my $power_agreement = Patterns::pattern('power_agreement');
my $power = Patterns::pattern('power');
my (@out, %seen);
for my $arg (@ARGV) {
    my ($ticker, $cik) = $arg =~ /^([A-Z.]+)=(\d+)$/ or die "not TICKER=CIK: $arg\n";
    my $self = $filer{$ticker} // '';
    my $dir = "$cache/$cik";
    my @subs = grep { -e } ("$dir/submissions.json", glob("$dir/CIK*-submissions-*.json"));
    open my $list, '-|', $^X, "$FindBin::Bin/results_8ks.pl", @subs or die "results_8ks.pl: $!\n";
    while (my $line = <$list>) {
        my ($filed, $acc, $primary) = split ' ', $line;
        (my $folder = $acc) =~ s/-//g;
        open my $ix, '<', "$dir/$folder/index.htm" or next;
        (my $index = do { local $/; <$ix> }) =~ s/\n//g;
        my @docs = do { my %u; grep { !$u{$_}++ } ($primary // (), $index =~ m{href="[^"]*/([^"/]+\.htm)"[^<]*</a></td>\s*<td[^>]*>EX-99}g) };
        for my $doc (@docs) {
            open my $h, '<:encoding(UTF-8)', "$dir/$folder/$doc" or next;
            my $text = Sentences::text_of(do { local $/; <$h> });
            my $own = $self ? (grep { $_->[0] eq $self } @parties)[0] : undef;
            for my $s (grep { length $_ <= 600 } Sentences::sentences($text)) {
                # Money, or power: a power purchase agreement's megawatts.
                my $is_money = index($s, '$') >= 0 && $s =~ $agreement && $s =~ $money;
                my $is_power = !$is_money && $s =~ $power_agreement && $s =~ $agreement && $s =~ $power;
                next unless $is_money || $is_power;
                next if $s =~ $headline;
                # Each other party named, where. (A release's fragments
                # needn't name the filer: "Executed three ten-year Fluidstack
                # leases ... $6.7 billion", TeraWulf's; whose deal it is is
                # read below.)
                my @named;
                for my $p (@parties) {
                    next if $p->[0] eq $self;
                    while ($s =~ /$p->[2]/g) {
                        # A guarantor here: named right after a guarantee's
                        # words ("backed by Google").
                        my $before = substr($s, $-[0] > 25 ? $-[0] - 25 : 0, $-[0] > 25 ? 25 : $-[0]);
                        push @named, [$p->[0], $-[0], scalar($before =~ $guarantee)];
                    }
                }
                next unless @named;
                # Each amount to the party named nearest it (within 150
                # characters), unless the words by it say it's not a
                # commitment (a size, a result, a whole backlog).
                # The amounts collected first: the matches below on the same
                # sentence would reset a /g loop's place in it, for ever.
                my @amounts;
                my $re = $is_money ? $money : $power;
                while ($s =~ /$re/g) { push @amounts, [$1, $2, $-[0], $+[0]] }
                for my $amount (@amounts) {
                    my ($n, $unit, $start, $end) = @$amount;
                    my $context = substr($s, $start > 60 ? $start - 60 : 0, ($start > 60 ? 60 : $start) + ($end - $start) + 30);
                    next if $context =~ $not_commitment;
                    # A guarantee by the words right beside this amount (40
                    # characters before, 30 after); a guarantor is party only
                    # to a guarantee's amount.
                    my $beside = substr($s, $start > 40 ? $start - 40 : 0, ($start > 40 ? 40 : $start) + ($end - $start) + 30);
                    my $is_guarantee = $beside =~ $guarantee ? 1 : 0;
                    my ($party, @rest) = sort { abs($a->[1] - $start) <=> abs($b->[1] - $start) } grep { $is_guarantee || !$_->[2] } @named;
                    next unless $party && abs($party->[1] - $start) <= 150;
                    # Whose deal: the filer's, unless another party is named
                    # before the amount and nearer it than the filer is (by
                    # name or by "we"): a deal between two others, the filer
                    # quoting it ("CoreWeave signs $14.2 billion ... deal with
                    # Meta", in Core Scientific's deck). A party named after
                    # the amount ("... backed by a $3.2 billion Google credit
                    # enhancement") leaves it the filer's.
                    my $side = $self;
                    my ($other) = grep { $_->[0] ne $party->[0] && $_->[1] < $start } @rest;
                    if ($other && abs($other->[1] - $start) <= 150) {
                        my @mine;
                        while ($s =~ /$first_person/g) { push @mine, $-[0] }
                        if ($own) { while ($s =~ /$own->[2]/g) { push @mine, $-[0] } }
                        my ($near) = sort { $a <=> $b } map { abs($_ - $start) } @mine;
                        $side = $other->[0] if !defined $near || abs($other->[1] - $start) < $near;
                    }
                    # Dollars, or megawatts (a gigawatt a thousand).
                    my ($usd, $mw) = $is_money ? (value_of($n, $unit), 0) : (0, do { (my $x = $n) =~ s/,//g; $unit =~ /^g/i ? $x * 1000 : $x });
                    next if $seen{"$side $party->[0] $usd $mw $acc"}++;
                    (my $said = $s) =~ s/\s+/ /g;
                    $said = substr($said, 0, 397) . '...' if length $said > 400;
                    # An option's value (renewals, extensions, "up to"), by
                    # the words beside it (60 before, 80 after).
                    my $around = substr($s, $start > 60 ? $start - 60 : 0, ($start > 60 ? 60 : $start) + ($end - $start) + 80);
                    my $is_option = $around =~ $option_value ? 1 : 0;
                    push @out, [$ticker, $side, $party->[0], $filed, $acc, $doc, $usd, ($s =~ $forward ? 1 : 0), $is_guarantee, $is_option, $said, $mw];
                }
            }
        }
    }
    close $list;
}

binmode STDOUT, ':encoding(UTF-8)';
print <<'HEAD';
//! The commitments companies announce, read by lib's perl/agreements_rs.pl
//! from their 8-Ks (items 1.01, 7.01, 8.01) and the press releases with
//! them: each sentence naming a party (src/parties.txt) with an amount and
//! an agreement's words, as said. Generated: regenerate rather than edit.

use super::agreements::Stated;

const fn d(y: i32, m: u32, day: u32) -> chrono::NaiveDate {
    match chrono::NaiveDate::from_ymd_opt(y, m, day) { Some(x) => x, None => panic!("a date") }
}

pub static STATED: &[Stated] = &[
HEAD
for my $r (sort { $a->[0] cmp $b->[0] || $a->[3] cmp $b->[3] || $a->[2] cmp $b->[2] } @out) {
    my ($t, $self, $party, $filed, $acc, $doc, $usd, $fwd, $guar, $opt, $said, $mw) = @$r;
    my ($y, $mo, $dd) = split /-/, $filed;
    my $b = sub { $_[0] ? 'true' : 'false' };
    printf "    Stated { ticker: %s, filer: %s, party: %s, filed: d(%d, %d, %d), accession: %s, document: %s, usd: %s, mw: %s, forward: %s, guarantee: %s, option: %s, said: %s },\n",
           rs($t), rs($self), rs($party), $y, $mo, $dd, rs($acc), rs($doc), sprintf('%.1f', $usd), sprintf('%.1f', $mw // 0), $b->($fwd), $b->($guar), $b->($opt), rs($said);
}
print "];\n";

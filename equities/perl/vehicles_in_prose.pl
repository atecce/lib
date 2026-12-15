#!/usr/bin/perl
# vehicles_in_prose.pl CIK-DIRECTORY: Tesla's vehicles produced and
# delivered by model before its releases tabled them (to Q4 2018), read
# from its results 8-Ks' prose ("In Q3, Tesla delivered 26,150 vehicles,
# of which 14,065 were Model S, 11,865 were Model X, and 220 were Model
# 3."), as Rust: production_in_prose() and deliveries_in_prose(), each a
# VehiclesByModel a quarter, oldest first (companies/tsla/
# filed_vehicles_in_prose.rs). Each figure read is said on standard error
# with its sentence, for review.
#
# Each exhibit's text is split into sentences and Penn Treebank tokens
# here (a number whole: "25,185", "2.4"; "%" apart; "U.S." one), and the
# sentences that could hold a count parsed by lib's parse (PARSE, by
# default lib's parse/target/release/parse: SuPar's biaffine parser on
# RoBERTa-large, trained on the Penn Treebank; Stanford Dependencies'
# relations). The words it asks about are few, so each is a pattern of its
# forms ("deliver(s|ed|ing)", "built"), not a lemma. A count (a number of
# at least 100) is read by the tree:
#
#   what it counts   the model names in the phrase it heads into (its head
#                    and what hangs from it, but another count's phrase):
#                    "14,065 were Model S", "28,425 Model S and Model X
#                    vehicles" (one figure for both); none, and its head a
#                    vehicle (car, delivery), the total; a total whose
#                    clause names the models elsewhere, theirs ("production
#                    of Model S and Model X ... limited to 22,137 vehicles",
#                    "Q1 Model S production of 12,851 vehicles")
#   which measure    up its heads: a word of delivering, or of producing
#                    (production, built, manufactured), or the subject of a
#                    predicate on the way ("Q1 deliveries totaled"); else
#                    the sentence's word for it, or the one before's
#   how exactly      "approximately", "approx", "about", "over", "almost",
#                    "nearly", "around" in its own phrase or just before it
#
# Its predicate is the first word up its path that the tree makes one (a
# subject, an object, an auxiliary or a copula hangs from it, or it's the
# root). A count is passed over whose clause (its predicate's phrase,
# without the side clauses, the predicate's participial remarks and the
# comparisons — "than ...", "from ..." — that don't hold it) is about
# something else: vehicles in transit, that slipped or were missed or in
# the pipeline; a week's, a day's, a half's, a year's or a run rate; the
# US's, a region's or countries'; with a resale value guarantee; a goal,
# plan, guidance, expectation, estimate, announcement, outlook or target;
# since inception; a range ("17,000 to 19,000"); or another quarter or a
# year. Of a quarter's readings (its release, then its shareholder
# letter), one filing's: the one with the most models, exact before
# approximate, then the later.
use strict;
use warnings;
use JSON::PP;
use File::Temp qw(tempfile);
use FindBin;

my $dir = shift // die "usage: vehicles_in_prose.pl CIK-DIRECTORY\n";
my $parser = $ENV{PARSE} // "$FindBin::Bin/../../parse/target/release/parse";
-x $parser or die "lib's parse missing: $parser (cargo build --release in parse/)\n";

# The results 8-Ks' exhibits (literals.pl's "form 8-K"), filed before
# the releases' tables, by the quarter each tells.
my %exhibits;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{$r->{form} // []}) {
        next unless $r->{form}[$i] eq '8-K' && ($r->{items}[$i] // '') =~ /\b2\.02\b/;
        my $filed = $r->{filingDate}[$i];
        next unless $filed ge '2012-07-01' && $filed lt '2019-04-10';
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        opendir my $d, "$dir/$acc" or next;
        push @{$exhibits{quarter_before($filed)}}, map { [$filed, "$dir/$acc/$_"] }
            sort grep { /\.htm$/ && $_ ne 'index.htm' && $_ ne $r->{primaryDocument}[$i] } readdir $d;
        closedir $d;
    }
}

# The last calendar quarter's end before a "YYYY-MM-DD".
sub quarter_before {
    my ($y, $m, $d) = split /-/, shift;
    for my $e ([12, 31], [9, 30], [6, 30], [3, 31]) {
        return sprintf '%04d-%02d-%02d', $y, @$e if $m > $e->[0] || ($m == $e->[0] && $d > $e->[1]);
    }
    return sprintf '%04d-12-31', $y - 1;
}

# A document's visible text (sentences.pl's), each paragraph and table
# cell apart.
sub text {
    my ($html) = @_;
    $html =~ s/<(script|style)\b.*?<\/\1>//gsi;
    $html =~ s/<\/(p|div|td|tr|li|h\d)>/\n/gi;
    $html =~ s/<[^>]+>/ /g;
    $html =~ s/&#160;|&nbsp;|&#xa0;|\xc2\xa0/ /gi;
    $html =~ s/&#8217;|&#x2019;|&#146;|\xe2\x80\x99/'/gi;
    $html =~ s/&#8211;|&#x2013;|&#150;|\xe2\x80\x93/-/gi;
    $html =~ s/&#\d+;|&#x[0-9a-f]+;/ /gi;
    $html =~ s/&amp;/&/g;
    $html =~ s/[ \t]+/ /g;
    $html =~ s/\n\s*/\n\n/g;
    return $html;
}

my $abbreviation = qr/^(Inc|Corp|Co|Ltd|No|vs|Mr|Ms|Mrs|Dr|St|Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sep|Sept|Oct|Nov|Dec|approx)$/;

# A text's sentences: at each paragraph or cell, and at a period, question
# or exclamation mark before a capital (not an abbreviation's period).
sub sentences {
    my ($text) = @_;
    my @out;
    for my $para (split /\n\n+/, $text) {
        my $start = 0;
        while ($para =~ /[.!?]["')]?\s+(?=["(]?[A-Z0-9])/g) {
            my $end = pos($para);
            my ($word) = substr($para, $start, $end - $start) =~ /(\S+?)[.!?]["')]?\s+$/;
            next if defined $word && $word =~ $abbreviation;
            push @out, substr($para, $start, $end - $start);
            $start = $end;
        }
        push @out, substr($para, $start);
    }
    return grep { /\S/ } @out;
}

# A sentence's Penn Treebank tokens: initials' abbreviations ("U.S.")
# whole; numbers whole ("25,185", "2.4"); words, hyphened and with
# apostrophes ("100D" one), an abbreviation's period kept ("Inc."), a possessive's "'s"
# apart; every other mark its own.
sub tokens {
    my ($s) = @_;
    my @t;
    while ($s =~ /\G\s*(?:((?:[A-Za-z]\.){2,})|(\d{1,3}(?:,\d{3})+(?:\.\d+)?(?![A-Za-z])|\d+(?:\.\d+)?(?![A-Za-z]))|([A-Za-z0-9]+(?:[-'][A-Za-z0-9]+)*)(\.?)|(\S))/gc) {
        if (defined $1) { push @t, $1 }
        elsif (defined $2) { push @t, $2 }
        elsif (defined $3) {
            my ($w, $dot) = ($3, $4);
            if ($w =~ /^(.+)('s)$/i) { push @t, $1, $2 } else { push @t, $w }
            if ($dot) { if ($w =~ $abbreviation) { $t[-1] .= '.' } else { push @t, '.' } }
        }
        else { push @t, $5 }
    }
    return map { { form => $_, lc => lc $_ } } @t;
}

# Sentences parsed by lib's parse, all at once (its model loads once):
# each token given its head (1-based; 0 the root) and relation.
sub parsed {
    my @sentences = @_;
    my ($fh, $path) = tempfile(UNLINK => 1);
    for my $s (@sentences) { print $fh join(' ', map { $_->{form} } @$s), "\n" }
    close $fh;
    open my $out, '-|', $parser . ' < ' . quotemeta($path) or die "parse: $!\n";
    my ($i, $k) = (0, 0);
    while (<$out>) {
        chomp;
        if ($_ eq '') { $i++; $k = 0; next }
        next if /^#/;
        my @f = split /\t/;
        @{$sentences[$i][$k++]}{qw(head rel)} = ($f[6], $f[7]);
    }
    close $out or die "parse failed\n";
}

# The words asked about, by their forms.
my $delivering = qr/^deliver(s|ed|ing|y|ies)?$/;
my $producing = qr/^(produc(e|es|ed|ing|tion)|build(s|ing)?|built|manufactur(e|es|ed|ing))$/;
my $counted = qr/^(vehicles?|cars?|deliver(y|ies)|sedans?|units?)$/;
my %hedge = map { $_ => 1 } qw(approximately approx approx. about over almost nearly around roughly);
my $other_matter = qr/transit|^(slip(s|ped|ping)?|miss(es|ed|ing)?|weeks?|weekly|days?|half|halves|years?|annual(ly|ized)?|annualize|rates?|run(s|ning)?|capacity|rvgs?|leas(e|es|ed|ing)|goals?|expect(s|ed|ing|ations?)?|plans?|planned|guidance|reservations?|orders?|will|affirm(s|ed|ing)?|inception|announcements?|estimates?|estimated|targets?|outlook|countr(y|ies)|pipeline|service|fleet|america|north|europe|european|china|chinese|asia)$/;
my $count_form = qr/^\d{1,3}(,\d{3})+$|^\d{3,}$/;

# A sentence's counts: [measure, model, figure, approximate].
sub counts {
    my ($quarter, $measure_before, @t) = @_;
    my ($q) = $quarter =~ /-(\d\d)-/;
    my $this = 'q' . ($q / 3);
    my @kids = map { [] } @t;
    push @{$kids[$t[$_]{head} - 1]}, $_ for grep { $t[$_]{head} > 0 } 0 .. $#t;
    my $value = sub { (my $n = $t[$_[0]]{form}) =~ s/,//g; $n };
    my $is_count = sub {
        my ($i) = @_;
        $t[$i]{form} =~ $count_form && $value->($i) >= 100
            && !($i < $#t && $t[$i + 1]{form} =~ /^(%|percent|kWh|miles|mph)$/);
    };
    # A range ("17,000 to 19,000", "15,000-17,000") is guidance, not a count.
    my $in_range = sub {
        my ($i) = @_;
        ($i + 2 <= $#t && $t[$i + 1]{form} =~ /^(to|-)$/ && $t[$i + 2]{form} =~ /^\d/)
            || ($i >= 2 && $t[$i - 1]{form} =~ /^(to|-)$/ && $t[$i - 2]{form} =~ /^\d/);
    };
    # A predicate, as the tree makes one: a subject, an object, an
    # auxiliary or a copula hangs from it, or it's the root.
    # A word with a subject, an object, an auxiliary or a copula: a
    # clause's (a fragment's root noun, "Record Q1 Model S production of
    # 7,535 vehicles", isn't one).
    my $clausal = sub {
        my ($i) = @_;
        grep { $t[$_]{rel} =~ /^(nsubj|nsubjpass|csubj|dobj|aux|auxpass|cop|expl)$/ } @{$kids[$i]};
    };
    my $predicate = sub {
        my ($i) = @_;
        $t[$i]{rel} eq 'root' || grep { $t[$_]{rel} =~ /^(nsubj|nsubjpass|csubj|dobj|aux|auxpass|cop|expl)$/ } @{$kids[$i]};
    };
    my $holds_count = sub { my ($i, $own) = @_; grep { $_ != $own && $is_count->($_) } $i, @{$kids[$i]} };
    my $path = sub { my ($i) = @_; my @p; my %seen; while ($i >= 0 && !$seen{$i}++) { push @p, $i; last unless $t[$i]{head}; $i = $t[$i]{head} - 1 } @p };
    # The model names in a phrase from `$from`, not descending into another
    # count's phrase nor into `%skip`.
    my $models = sub {
        my ($from, $own, %skip) = @_;
        my (%seen, %names);
        my @stack = ($from);
        while (defined(my $i = pop @stack)) {
            next if $seen{$i}++ || $skip{$i};
            next if $i != $from && $holds_count->($i, $own);
            my $f = $t[$i]{form};
            # A model, or its plural ("56,065 Model 3s").
            if ($f =~ /^(S|X|3)s?$/) {
                my $name = $1;
                my $before = $i > 0 ? $t[$i - 1]{form} : '';
                my $two = $i > 1 ? $t[$i - 2]{form} : '';
                $names{$name} = 1 if $before eq 'Model' || ($before eq 'and' && $two =~ /^(S|X)$/);
            }
            push @stack, @{$kids[$i]};
        }
        return sort keys %names;
    };
    my $what_of = sub {
        my @n = @_;
        return undef unless @n;
        return 'S/X' if "@n" eq 'S X';
        return @n == 1 ? $n[0] : undef;
    };
    my $sentence_measure = (grep { $_->{lc} =~ $delivering } @t) ? 'Deliveries'
                         : (grep { $_->{lc} =~ $producing } @t) ? 'Production' : $measure_before;
    my @out;
    for my $c (grep { $is_count->($_) && !$in_range->($_) } 0 .. $#t) {
        next unless $t[$c]{head};
        my @up = $path->($c);
        my %on_path = map { $_ => 1 } @up;
        my $h = $t[$c]{head} - 1;
        my ($p) = grep { $predicate->($_) } @up[1 .. $#up];
        $p //= $up[-1];
        # Its clause: the predicate's phrase, without side clauses and
        # comparisons off its path.
        my (@clause, %seen);
        my @stack = ($p, @up);
        while (defined(my $i = pop @stack)) {
            next if $seen{$i}++;
            push @clause, $i;
            for my $k (@{$kids[$i]}) {
                next if $on_path{$k};
                # Side clauses; a predicate's participial remarks ("produced
                # 12,807 vehicles, exceeding our target"), not a noun's
                # ("vehicles delivered since inception", its own).
                next if $t[$k]{rel} =~ /^(rcmod|ccomp|advcl|parataxis|conj|dep)$/;
                next if $t[$k]{rel} =~ /^(partmod|infmod|xcomp|vmod)$/ && $predicate->($i);
                # Comparisons ("than guidance", "from Q1", "over Q2").
                next if $t[$k]{lc} =~ /^(than|compared|versus|vs\.?)$/;
                next if $t[$k]{rel} eq 'prep' && $t[$k]{lc} =~ /^(from|over)$/;
                push @stack, $k;
            }
        }
        my $elsewhere = grep {
            my $x = $t[$_];
            $x->{lc} =~ $other_matter || $x->{form} =~ /^(US|U\.S\.)$/
                || ($x->{form} =~ /^Q[1-4]$/ && $x->{lc} ne $this) || $x->{form} =~ /^(19|20)\d\d$/
        } @clause;
        next if $elsewhere;
        # What it counts.
        my $what = $what_of->($models->($h, $c, $c => 1));
        if (!defined $what) {
            next unless $t[$h]{lc} =~ $counted;
            # A total whose clause names its models elsewhere: a noun on its
            # path ("Model S production of"), or its predicate's subject.
            my @named;
            # Up to its predicate, not into another count's phrase.
            for my $a (@up[1 .. $#up]) {
                last if $holds_count->($a, $c);
                @named = $models->($a, $c, map { $_ => 1 } grep { $_ != $a } @up) if !$clausal->($a) && $t[$a]{form} =~ /^[A-Za-z]/ && !@named;
                last if $a == $p;
            }
            for my $s (grep { $t[$_]{rel} =~ /^nsubj/ } @{$kids[$p]}) { @named = $models->($s, $c) unless @named }
            $what = $what_of->(@named) // 'total';
        }
        # Which measure.
        my $measure;
        for my $a (@up) {
            last if $measure;
            $measure = 'Deliveries' if $t[$a]{lc} =~ $delivering;
            $measure = 'Production' if $t[$a]{lc} =~ $producing;
            for my $s (grep { $t[$_]{rel} =~ /^nsubj/ } @{$kids[$a]}) {
                $measure //= 'Deliveries' if $t[$s]{lc} =~ /^deliver(y|ies)$/;
                $measure //= 'Production' if $t[$s]{lc} eq 'production';
            }
        }
        $measure //= $sentence_measure // next;
        # How exactly: a hedge in its own phrase, or just before it.
        my @own = grep { $t[$_]{head} - 1 == $c } 0 .. $#t;
        push @own, map { my $k = $_; grep { $t[$_]{head} - 1 == $k } 0 .. $#t } @own;
        push @own, grep { $_ >= 0 } $c - 2, $c - 1;
        my $approximate = (grep { $hedge{$t[$_]{lc}} } @own) ? 1 : 0;
        push @out, [$measure, $what, $value->($c), $approximate];
    }
    return @out;
}

# Each exhibit's sentences that could hold a count, tokenized, then parsed
# all at once.
my (@all, @where);
for my $quarter (sort keys %exhibits) {
    for my $e (@{$exhibits{$quarter}}) {
        my ($filed, $path) = @$e;
        open my $h, '<', $path or next;
        my $text = text(do { local $/; <$h> });
        close $h;
        for my $sentence (sentences($text)) {
            my @s = tokens($sentence);
            next if @s > 120 || !@s;
            next unless grep { $_->{form} =~ $count_form } @s;
            next unless grep { $_->{lc} =~ $delivering || $_->{lc} =~ $producing || $_->{lc} =~ $counted || $_->{form} eq 'Model' } @s;
            push @all, \@s;
            push @where, [$quarter, $filed];
        }
    }
}
parsed(@all);

# Each quarter's figures by filing: measure => filed => model => [figure,
# approximate].
my %read;
my $before;
for my $n (0 .. $#all) {
    my ($quarter, $filed) = @{$where[$n]};
    $before = undef if $n == 0 || $where[$n - 1][1] ne $filed;
    my @c = counts($quarter, $before, @{$all[$n]});
    $before = @c ? $c[0][0] : undef;
    for my $c (@c) {
        my ($measure, $what, $value, $approximate) = @$c;
        warn sprintf "%s %s %s %-5s %7d%s\t%s\n", $quarter, $filed, $measure, $what, $value, $approximate ? ' ~' : '',
            join(' ', map { $_->{form} } @{$all[$n]});
        # A filing's first reading of a model, but an exact one over an
        # approximate ("Over 250 Model S deliveries", then "We delivered
        # 253 Model S").
        my $had = $read{$quarter}{$measure}{$filed}{$what};
        $read{$quarter}{$measure}{$filed}{$what} = [$value, $approximate] if !$had || ($had->[1] && !$approximate);
    }
}

# Each quarter's figures (measure => model => [figure, approximate]) from
# one filing, so they're one reckoning, not a release's and a letter's
# revision mixed: the one with the most models, exact before approximate,
# then the later.
my %figures;
for my $quarter (keys %read) {
    for my $measure (keys %{$read{$quarter}}) {
        my $by = $read{$quarter}{$measure};
        my $score = sub {
            my $f = $by->{$_[0]};
            my $models = grep { $_ ne 'total' } keys %$f;
            my $approximate = grep { $_->[1] } values %$f;
            return ($approximate ? 0 : 100) + 10 * $models + (exists $f->{total} ? 1 : 0);
        };
        my ($best) = sort { $score->($b) <=> $score->($a) || $b cmp $a } keys %$by;
        $figures{$quarter}{$measure} = $by->{$best};
    }
}

print "//! Tesla's vehicles produced and delivered by model, each quarter before\n";
print "//! its releases tabled them, as their prose says it: synthesized from\n";
print "//! its results 8-Ks by lib's perl/vehicles_in_prose.pl (lib's parse:\n";
print "//! SuPar's biaffine parser). Generated: regenerate rather than edit.\n\n";
print "use super::VehiclesByModel;\n";
for my $measure (qw(Production Deliveries)) {
    my $fn = lc($measure) . '_in_prose';
    print "\n/// Each quarter's VehiclesByModel ($measure), oldest first.\n";
    print "pub fn $fn() -> &'static [VehiclesByModel] {\n    static ALL: &[VehiclesByModel] = &[\n";
    for my $quarter (sort keys %figures) {
        my $f = $figures{$quarter}{$measure} or next;
        my $v = sub { my $x = $f->{$_[0]}; $x ? "Some($x->[0].0)" : 'None' };
        my $approximate = (grep { $_->[1] } values %$f) ? 'true' : 'false';
        my ($y, $m, $d) = split /-/, $quarter;
        print "        VehiclesByModel {\n";
        printf "            date: chrono::NaiveDate::from_ymd_opt(%d, %d, %d).unwrap(),\n", $y, $m, $d;
        print "            p: crate::Period::ThreeMonths,\n";
        print "            measure: crate::breakdown::Measure::$measure,\n";
        printf "            model_3_y: %s,\n            model_s_x: %s,\n            model_s: %s,\n            model_x: %s,\n", $v->('3'), $v->('S/X'), $v->('S'), $v->('X');
        printf "            other_models: None,\n            total: %s,\n            approximate: %s,\n", $v->('total'), $approximate;
        print "        },\n";
    }
    print "    ];\n    ALL\n}\n";
}

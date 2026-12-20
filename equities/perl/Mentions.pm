package Mentions;
# Companies a text names, by the SEC's list of listed companies
# (company_tickers.json: each ticker and its company's name): the first
# step of recognizing entities in the news, a registry before any model.
# A company is named by an alias of its name (the SEC's title cleaned of
# its legal form, "Palo Alto Networks Inc" as "Palo Alto Networks", and
# shorter by its generic last words, "Palo Alto") in any case, or by its
# ticker as a word in capitals. Aliases that are words of their own
# ("Target" aside, which is a company before it's a word) and tickers
# that are (AI, CEO, ETF...) don't count. Served by glued ("mentions").
use strict;
use warnings;
use JSON::PP;

# Legal forms and share classes the SEC's titles end with.
my $FORM = qr/(?:,?\s+(?:inc|incorporated|corp|corporation|co|company|ltd|limited|plc|llc|lp|l\.p|sa|s\.a|nv|n\.v|ag|se|holdings?|group|class [a-z]|common stock|adr|ads|the)\.?)+$/i;
# Generic words a name drops in a headline ("Networks", "Technologies").
my %GENERIC = map { $_ => 1 } qw(networks technologies technology systems software solutions semiconductor semiconductors
    communications international industries enterprises therapeutics pharmaceuticals biosciences sciences financial
    bancorp brands entertainment platforms labs interactive global worldwide);
# Aliases and tickers that are everyday words or headline jargon.
my %WORD = map { $_ => 1 } qw(ai ceo cfo ipo etf usa us uk eu fed sec ftc doj gdp cpi eps ev it on now all are can one
    for big new best key well good next live real fast open life safe plus core first general american national united
    global capital energy health data cloud power gold silver alpha beta value growth income target news);

# A one-word alias that's an everyday word (the system's word list, its
# lowercase entries) names a company only among the largest (the SEC
# lists them roughly by size): Apple and Oracle, not Frontier Group.
my $LARGEST = 300;
my %everyday;
if (open my $d, '<', '/usr/share/dict/words') {
    while (<$d>) { chomp; $everyday{$_} = 1 if /^[a-z]+$/ }
}

my (%alias, %ticker_name);

sub load {
    my ($path) = @_;
    return if %alias;
    open my $f, '<', $path or die "$path: $!\n";
    my $j = decode_json(do { local $/; <$f> });
    close $f;
    # In the SEC's order ("0", "1", ...): the first listed with an alias keeps it.
    for my $rank (sort { $a <=> $b } keys %$j) {
        my $c = $j->{$rank};
        my ($ticker, $title) = ($c->{ticker}, $c->{title});
        next unless $ticker && $title;
        $ticker_name{$ticker} //= $title;
        (my $name = $title) =~ s{/[A-Z]{2,3}/?$}{};    # "WELLS FARGO & COMPANY/MN"
        $name =~ s/$FORM//;
        $name =~ s/[\s&,]+$//;                          # "WELLS FARGO &"
        my @words = split /\s+/, $name;
        my $one_word_name = @words == 1;
        # The name, then shorter by generic last words ("Akamai" of
        # "Akamai Technologies"), never to an everyday word it wasn't
        # ("Digital" of "Digital Brands").
        while (@words) {
            my $a = lc join ' ', @words;
            last if length($a) < 3 || $WORD{$a};
            last if @words == 1 && !$one_word_name && $everyday{$a};
            last if @words == 1 && $everyday{$a} && $rank >= $LARGEST;
            $alias{$a} //= $ticker;
            last unless $GENERIC{lc $words[-1]} && @words > 1;
            pop @words;
        }
    }
}

# The tickers a text names, in the order it names them, each once.
sub mentions {
    my ($text, $path) = @_;
    load($path);
    my $lower = lc $text;
    my (@out, %seen);
    my @hits;
    # Aliases, longest first so "palo alto networks" isn't also "palo alto".
    my @words = $lower =~ /([a-z0-9&.'-]+)/g;
    for my $n (reverse 1 .. 5) {
        for my $i (0 .. @words - $n) {
            my $a = join ' ', @words[$i .. $i + $n - 1];
            $a =~ s/['’]s$//;
            push @hits, [$i, $alias{$a}] if $alias{$a};
        }
    }
    # Tickers: capitals as a word, three letters or more, not a word.
    while ($text =~ /(?<![A-Za-z0-9])([A-Z]{3,5})(?![A-Za-z0-9])/g) {
        my $t = $1;
        push @hits, [pos($text) / 1000, $t] if $ticker_name{$t} && !$WORD{lc $t};
    }
    for my $h (sort { $a->[0] <=> $b->[0] } @hits) {
        push @out, $h->[1] unless $seen{$h->[1]}++;
    }
    return @out;
}

sub name_of { $ticker_name{$_[0]} }

# The registry as Rust (equities::mentions's table): the aliases and the
# tickers with their names, each sorted for a binary search, and the
# words no ticker is read as. Built here, where the system's word list
# is; the phone has none.
sub rust {
    my ($path) = @_;
    load($path);
    my $q = sub { my $s = shift; $s =~ s/\\/\\\\/g; $s =~ s/"/\\"/g; "\"$s\"" };
    my $out = "//! The SEC's listed companies as the news names them (perl/Mentions.pm,\n"
            . "//! from company_tickers.json): generated, regenerate rather than edit:\n"
            . "//!     perl/mentions_rs.pl company_tickers.json > equities/src/mentions_table.rs\n\n"
            . "/// Each alias (lower case) and the ticker it names, sorted by alias.\n"
            . "pub static ALIASES: &[(&str, &str)] = &[\n";
    $out .= "    (" . $q->($_) . ", " . $q->($alias{$_}) . "),\n" for sort keys %alias;
    $out .= "];\n\n/// Each ticker and its company's name as the SEC writes it, sorted by ticker.\n"
          . "pub static TICKERS: &[(&str, &str)] = &[\n";
    $out .= "    (" . $q->($_) . ", " . $q->($ticker_name{$_}) . "),\n" for sort keys %ticker_name;
    $out .= "];\n\n/// Words in capitals that are words, not tickers (lower case, sorted).\n"
          . "pub static WORDS: &[&str] = &[" . join(', ', map { $q->($_) } sort keys %WORD) . "];\n";
    return $out;
}

1;

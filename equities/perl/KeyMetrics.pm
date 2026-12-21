package KeyMetrics;
# A periodic report's key metrics section: where a company states the
# operating metrics it measures itself by, past its statements (Cloudflare's
# "Key Business Metrics": large customers, dollar-based net retention;
# Robinhood's "Key Performance Metrics": funded customers, platform assets;
# Okta's, Tesla's production and deliveries), found by its heading, not by
# company: of the mentions of "key business|performance|operating metrics"
# in a 10-Q or 10-K, the one followed by the most table rows with figures
# before the discussion moves on (its results of operations, its liquidity).
# Its tables' rows (Tables.pm) and its sentences with a figure.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Tables;

my $HEADING = qr/key\s+(?:business|performance|operating|financial\s+and\s+operating)\s+(?:metrics|indicators|measures)/i;
my $NEXT = qr/(?:components\s+of\s+(?:our\s+)?results\s+of\s+operations|results\s+of\s+operations\b|liquidity\s+and\s+capital\s+resources)/i;

# HTML's character references undone: "&gt;", "&#8217;", "&#x27;".
sub entities {
    my ($s) = @_;
    $s =~ s/&#x([0-9a-f]+);/chr(hex $1)/gie;
    $s =~ s/&#(\d+);/chr($1)/ge;
    my %named = (amp => '&', lt => '<', gt => '>', quot => '"', apos => "'", nbsp => ' ', rsquo => "'", lsquo => "'", ldquo => '"', rdquo => '"', mdash => '—', ndash => '–');
    $s =~ s/&(\w+);/$named{$1} \/\/ "&$1;"/ge;
    return $s;
}

# A table row that has a figure: "6,268", "(1,234)", "$ 12.5", "98 %".
sub figure { $_[0] =~ /^\(?\$?\s*-?[\d,]*\.?\d+\s*\)?\s*(%|x)?$/ }

# The section's HTML: from the best mention of the heading to the next
# part of the discussion (or 60,000 characters on).
sub section {
    my ($html) = @_;
    my ($best, $rows) = (undef, 0);
    while ($html =~ /$HEADING/g) {
        my $at = $-[0];
        my $rest = substr($html, $at, 60_000);
        # The next part begins after the section's own opening lines.
        if ($rest =~ /$NEXT/g) { my $end = $-[0]; $rest = substr($rest, 0, $end) if $end > 2_000 }
        my $n = 0;
        for my $row (split /\n/, Tables::text($rest)) {
            my (undef, @cells) = split /\t/, $row;
            $n++ if grep { figure(s/^\s+|\s+$//gr) } @cells;
        }
        ($best, $rows) = ($rest, $n) if $n > $rows || (!defined $best && $rest =~ /\d/);
    }
    return $best;
}

# The section's rows with figures, as [label, figures...], and its
# sentences with a figure (its visible text, tags out).
sub read {
    my ($html) = @_;
    my $s = section($html) // return ([], []);
    my @rows;
    for my $row (split /\n/, Tables::text($s)) {
        my ($label, @cells) = split /\t/, $row;
        next unless defined $label && $label =~ /[A-Za-z]/;
        $label = entities($label) =~ s/\s+/ /gr =~ s/^\s+|\s+$//gr;
        # A table's own header: its units ("(in millions)"), its years.
        next if $label =~ /^\(?\s*(?:in|dollars in|amounts in)\s+(?:millions|billions|thousands)/i;
        my @figures = grep { figure($_) } map { s/^\s+|\s+$//gr } @cells;
        next if @figures && !grep { !/^(?:19|20)\d\d$/ } @figures;
        push @rows, [$label, @figures] if @figures;
    }
    (my $text = $s) =~ s/<table\b.*?<\/table>/ /gsi;
    $text =~ s/<[^>]+>/ /g;
    $text =~ s/&#8217;|&#39;|&apos;/'/g;
    $text =~ s/&#(\d+);/chr($1)/ge;
    $text =~ s/&nbsp;|&#160;/ /g;
    $text =~ s/&amp;/&/g;
    $text =~ s/\s+/ /g;
    my @sentences = grep { /\d/ && /[a-z]/ && length > 30 } split /(?<=[.;])\s+(?=[A-Z])/, $text;
    return (\@rows, \@sentences);
}

1;

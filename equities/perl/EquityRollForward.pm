package EquityRollForward;
# The fourth statement, read for any company: the statement of
# stockholders' equity as a roll-forward. Its page (the filing's
# "Statement(s) of [changes in] stockholders'/shareholders' equity") has
# equity's components for columns (Total, common stock, paid-in capital,
# retained earnings, …) and events for rows; its Total column, read by
# element (Elemental::page): each balance row (an element starting
# StockholdersEquity, its label dated "at Dec. 31, 2024") closes one
# period and opens the next, and the rows between are that period's
# events (net income, stock-based compensation, repurchases, dividends,
# other comprehensive income), share counts (no dollar total) left out.
# Equity at the start plus its events is equity at the end: clean surplus,
# checked.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Elemental;

my %month = (Jan => 1, Feb => 2, Mar => 3, Apr => 4, May => 5, Jun => 6, Jul => 7, Aug => 8, Sep => 9, Oct => 10, Nov => 11, Dec => 12);
# Its title, however a company words it ("Statements of Changes in Equity",
# "… Redeemable Convertible Preferred Stock and Stockholders' Equity
# (Deficit)", "Shareholders' Equity"): a statement of equity or deficit,
# not another statement that names it.
sub equity_title {
    my ($n) = @_;
    return $n =~ /statements?\b/i && $n =~ /\b(?:equity|deficit)\b/i
        && $n !~ /parenthetical|comprehensive|cash\s+flows?|operations|financial\s+condition|balance\s+sheets?|income\b/i;
}

# A filing's equity page, or undef: a statement page (its menu category),
# not a note's.
sub page_of {
    my ($acc) = @_;
    open my $f, '<', "$acc/FilingSummary.xml" or return undef;
    my $x = do { local $/; <$f> };
    while ($x =~ m{<Report\b(.*?)</Report>}gs) {
        my $r = $1;
        my ($file) = $r =~ m{<HtmlFileName>([^<]+)</HtmlFileName>} or next;
        my ($name) = $r =~ m{<ShortName>([^<]+)</ShortName>} or next;
        my ($menu) = $r =~ m{<MenuCategory>([^<]+)</MenuCategory>};
        next if defined $menu && $menu ne 'Statements';
        return "$acc/$file" if equity_title($name) && -f "$acc/$file";
    }
    return undef;
}

# A component's balance row in a page turned sideways (Apple's: periods as
# columns, each component's beginning and ending balances as rows).
my $BALANCE = qr/^(?:StockholdersEquity|CommonStocksIncludingAdditionalPaidInCapital|CommonStockValue|AdditionalPaidInCapital(?:CommonStock)?|RetainedEarningsAccumulatedDeficit|AccumulatedOtherComprehensiveIncomeLossNetOfTax|TreasuryStockValue|TreasuryStockCommonValue|MinorityInterest)/;

# A page's roll-forwards: [{ from, to, start, end, events => [[element, label, amount]...] }...],
# in dollars, the Total column's.
sub roll_forwards {
    my ($path) = @_;
    my $p = Elemental::page($path);
    my $scale = $p->{scale};
    # Sideways: a column a period; its start the first total balance, its
    # end the last, its events every row that isn't a component's balance
    # (the components' events sum to the total's change).
    if (@{ $p->{columns} }) {
        my @out;
        for my $c (0 .. $#{ $p->{columns} }) {
            my ($months, $to) = @{ $p->{columns}[$c] };
            my @totals = grep { $_->[0] =~ /^StockholdersEquity/ && defined $_->[2][$c] } @{ $p->{rows} };
            next unless @totals >= 2;
            my @events = map { [$_->[0], $_->[1], $_->[2][$c] * $scale] }
                         grep { $_->[0] !~ $BALANCE && defined $_->[2][$c] && !defined $_->[3] } @{ $p->{rows} };
            push @out, { from => "$months months to", to => $to, start => $totals[0][2][$c] * $scale, end => $totals[-1][2][$c] * $scale, events => \@events };
        }
        return @out;
    }
    # The Total column, by its header ("Total", "Total Stockholders'
    # Equity"): first at Robinhood, last at NVIDIA, where share counts come
    # first; the last column where none says so.
    open my $h, '<', $path or return ();
    my $html = do { local $/; <$h> };
    my @heads = map { Elemental::text($_) } $html =~ m{<th class="th"[^>]*>(.*?)</th>}gs;
    my ($t) = grep { $heads[$_] =~ /^total\b/i || $heads[$_] =~ /\btotal\s+(?:stockholders|shareholders|equity)/i } reverse 0 .. $#heads;
    my $width = (sort { $b <=> $a } map { scalar @{ $_->[2] } } @{ $p->{rows} })[0] // 1;
    # Surer than any header (two rows of them, spans, at AMD): in a balance
    # row the Total is the figure the others sum to.
    for my $b (grep { $_->[0] =~ /^StockholdersEquity/ } @{ $p->{rows} }) {
        my @v = @{ $b->[2] };
        my @have = grep { defined $v[$_] } 0 .. $#v;
        next unless @have >= 3;
        my ($sum) = (0);
        $sum += $v[$_] for @have;
        my ($j) = grep { abs(2 * $v[$_] - $sum) <= 1 + 1e-6 * abs($v[$_]) } @have;
        if (defined $j) { $t = $j; last }
    }
    $t //= $width - 1;
    my (@out, $open);
    for my $r (@{ $p->{rows} }) {
        my ($element, $label, $figures) = @$r;
        my $total = $figures->[$t];
        next unless defined $total;
        next if $element =~ /Shares|NumberOf/ && $element !~ /Value|Amount|Cost/;
        # A balance row: dated in its label ("at Dec. 31, 2024"), or not
        # (Apple's "Beginning balances"): then known by its place, the page's.
        if ($element =~ /^StockholdersEquity/) {
            my $date = $label =~ /\b([A-Z][a-z]{2})\.?\s+(\d{1,2}),\s+(\d{4})/
                ? sprintf('%04d-%02d-%02d', $3, $month{$1} // 0, $2) : "$path#" . scalar(@out);
            if ($open && @{ $open->{events} }) {
                $open->{to} = $date;
                $open->{end} = $total * $scale;
                push @out, $open;
            }
            $open = { from => $date, start => $total * $scale, events => [] };
            next;
        }
        next unless $open;
        # A share count in the Total column (NVIDIA's ending shares
        # outstanding): not dollars.
        next if $element =~ /Shares|NumberOf/ && $element !~ /Value|Amount|Cost/;
        push @{ $open->{events} }, [$element, $label, $total * $scale];
    }
    return @out;
}

# Each roll-forward's difference: end less start less the events (a
# subtotal counted with its parts shows here, as does a missed row).
sub gap {
    my ($r) = @_;
    my $sum = 0;
    $sum += $_->[2] for @{ $r->{events} };
    return $r->{end} - $r->{start} - $sum;
}

1;

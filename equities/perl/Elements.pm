package Elements;
# The standards before the wordings: one statement's lines over a
# company's filings by their XBRL elements, read from each filing's report
# page (FilingSummary.xml's R pages: every line's label cell links its
# element, "defref_us-gaap_SellingAndMarketingExpense"). Per element: how
# many filings print it, its first and last period end, every wording it
# was printed under, and the item of lib's it is (Items.pm's tags), if
# any: the many-to-many between the standards and the phrasing, with the
# items at its center. Served by glued ("elements").
use strict;
use warnings;
use Items;
use ReportLabels;
use Tables;

# A report page's lines: [element, label], in order; abstracts (headings) left out.
sub lines {
    my ($file) = @_;
    open my $f, '<', $file or return ();
    my $html = do { local $/; <$f> };
    close $f;
    my @out;
    while ($html =~ m{<td class="pl[^"]*"[^>]*>\s*<a\b[^>]*defref_([A-Za-z0-9-]+)_([A-Za-z0-9]+)'[^>]*>(.*?)</a>}gs) {
        my ($prefix, $name, $label) = ($1, $2, $3);
        next if $name =~ /Abstract$/;
        $label =~ s/<[^>]+>//g;
        $label =~ s/&amp;/&/g; $label =~ s/&#8217;|&rsquo;/'/g; $label =~ s/&nbsp;/ /g;
        $label =~ s/\s+/ /g; $label =~ s/^\s+|\s+$//g;
        push @out, [$prefix eq 'us-gaap' ? $name : "$prefix:$name", $label];
    }
    return @out;
}

# The item an element is: a us-gaap element by its bare name, another
# taxonomy's as the items' tags write it ("ifrs-full_X", "jppfs_cor:X").
sub item_of {
    my ($element) = @_;
    return $Items::ITEM_OF_TAG{$element} if $Items::ITEM_OF_TAG{$element};
    (my $underscored = $element) =~ s/:/_/;
    return $Items::ITEM_OF_TAG{$underscored};
}

# (filings, [element, count, first, last, item or '', {label => count}]...),
# most common first.
sub elements {
    my ($dir, $want) = @_;
    die "no such directory: $dir\n" unless -d $dir;
    my (%count, %first, %last, %labels);
    my $filings = 0;
    for my $acc (glob "$dir/*") {
        my $file = ReportLabels::report($acc, $want) or next;
        my ($text) = split /\n\s*\n/, Tables::file($file);
        my $end = ReportLabels::day(($text // '') =~ /\b([A-Z][a-z]{2})\.? (\d{1,2}), (\d{4})\b/) // '?';
        $filings++;
        my %seen;
        for my $l (lines($file)) {
            my ($element, $label) = @$l;
            $labels{$element}{$label}++;
            next if $seen{$element}++;
            $count{$element}++;
            $first{$element} = $end if !defined $first{$element} || $end lt $first{$element};
            $last{$element} = $end if !defined $last{$element} || $end gt $last{$element};
        }
    }
    my @rows = map { [$_, $count{$_}, $first{$_}, $last{$_}, item_of($_) // '', $labels{$_}] }
               sort { $count{$b} <=> $count{$a} || $a cmp $b } keys %count;
    return ($filings, @rows);
}

1;

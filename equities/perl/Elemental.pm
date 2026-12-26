package Elemental;
# A statement read by its XBRL elements rather than its wordings: a
# filing's report page (FilingSummary.xml's R page) as rows of element,
# label and figures, its columns' periods and its scale. The general
# reader for filings since XBRL (2009 on): a field per element, named by
# the item of lib's it is (Items.pm's tags) or else by the element; no
# regex of a company's own. elemental.pl writes a company's typed
# statements from it.
use strict;
use warnings;
use Elements;
use Items;
use Patterns;

my %month = (Jan => 1, Feb => 2, Mar => 3, Apr => 4, May => 5, Jun => 6, Jul => 7, Aug => 8, Sep => 9, Oct => 10, Nov => 11, Dec => 12);

sub text {
    my ($s) = @_;
    $s =~ s/<[^>]+>//g;
    $s =~ s/&#160;|&nbsp;/ /g; $s =~ s/&amp;/&/g; $s =~ s/&#8217;|&rsquo;/'/g;
    $s =~ s/\s+/ /g; $s =~ s/^\s+|\s+$//g;
    return $s;
}

# A figure as printed ("$ 1,234", "(56)", "—") as a number, or undef.
sub figure {
    my ($s) = @_;
    $s = text($s);
    $s =~ s/[\$\s]//g;
    return undef if $s eq '' || $s =~ /^[-—–]+$/;
    my $negative = $s =~ s/^\((.*)\)$/$1/;
    $s =~ s/,//g;
    # A percentage ("24.00%", a customer's share of revenue) as a fraction.
    my $percent = $s =~ s/%$//;
    return undef unless $s =~ /^-?\d+(\.\d+)?$/;
    $s /= 100 if $percent;
    return $negative ? -$s : $s + 0;
}

# A page: { scale => dollars per unit printed, columns => [[months or 0, "YYYY-MM-DD"]...],
#           rows => [[element, label, [figure...], member, header]...], title }.
sub page {
    my ($file) = @_;
    open my $f, '<', $file or die "$file: $!\n";
    my $html = do { local $/; <$f> };
    close $f;
    my ($title) = $html =~ m{<th class="tl"[^>]*>(.*?)</th>}s;
    $title = text($title // '');
    my $scale = $title =~ /\$ in Millions/i ? 1e6 : $title =~ /\$ in Thousands/i ? 1e3 : $title =~ /\$ in Billions/i ? 1e9 : 1;
    # The groups ("3 Months Ended", colspan 2) and the dates under them.
    my (@groups, @dates);
    while ($html =~ m{<th class="th"(?: colspan="(\d+)")?[^>]*>(.*?)</th>}gs) {
        my ($span, $t) = ($1 // 1, text($2));
        if ($t =~ Patterns::pattern('report_months')) { push @groups, ($1) x $span; next }
        # A blank group over a column of a day, no period (Alphabet's Q3 2025
        # segments open with the EU's fine of 5 September): held, so the
        # columns after it keep their periods.
        if ($t eq '') { push @groups, (0) x $span; next }
        # The date, and on some pages its units after it (src/patterns/xbrl.txt).
        if ($t =~ Patterns::pattern('report_date')) { push @dates, sprintf("%04d-%02d-%02d", $3, $month{$1}, $2) }
    }
    my @columns = map { [$groups[$_] // 0, $dates[$_]] } 0 .. $#dates;
    my @rows;
    # Rows "ro" and "re", totals "rou" and "reu" (underlined), and the like.
    # A header row ("rh") naming an axis's member ("ProductOrServiceAxis=
    # us-gaap_SubscriptionAndCirculationMember"): the rows under it, to the
    # next, are that member's; before any, the whole's.
    # The header itself, as Facts.pm reads it: its link's "axis=member"
    # (the first of its axes; the page links no other) and its label, the
    # members' wordings joined by " | ".
    my ($member, $header);
    while ($html =~ m{<tr class="(r[a-z]*)"[^>]*>(.*?)</tr>}gs) {
        my ($class, $tr) = ($1, $2);
        if ($class eq 'rh') {
            ($member) = $tr =~ m{defref_[A-Za-z0-9_-]+Axis=[A-Za-z0-9-]+_([A-Za-z0-9]+?)(?:Member)?'};
            my ($link) = $tr =~ m{defref_([A-Za-z0-9_=-]+)'};
            my ($wording) = $tr =~ m{<a\b[^>]*>(.*?)</a>}s;
            $header = { link => $link // '', label => text($wording // '') };
            # Members of two axes, the first the consolidation's ("Operating
            # segments | CMBU", Micron's since fiscal 2026): the link names
            # that generic one alone, the label the segment too, last. And
            # a link to an axis alone, no member ("MajorCustomersAxis",
            # CoreWeave's "Customer A"): the label is the member's.
            my $axis_alone = $tr =~ m{defref_[A-Za-z0-9_-]+Axis'};
            if (($axis_alone || $tr =~ m{ConsolidationItemsAxis=}) and my ($last) = $tr =~ m{>(?:[^<]*\|)?\s*([^<|]+?)\s*</a>}) {
                next unless $axis_alone || $tr =~ m{>[^<]*\|};
                (my $m = $last) =~ s/[^A-Za-z0-9]+(.)?/defined $1 ? uc $1 : ''/ge;
                $m =~ s/Member$//;
                $member = ucfirst $m if $m ne '';
            }
            next;
        }
        my ($prefix, $name, $label) = $tr =~ m{<td class="pl[^"]*"[^>]*>\s*<a\b[^>]*defref_([A-Za-z0-9-]+)_([A-Za-z0-9]+)'[^>]*>(.*?)</a>}s or next;
        next if $name =~ /Abstract$/;
        my @cells = $tr =~ m{<td class="(?:nump|num|text)[^"]*"[^>]*>(.*?)</td>}gs;
        push @rows, [$prefix eq 'us-gaap' ? $name : "$prefix:$name", text($label), [map { figure($_) } @cells], $member, $header];
    }
    return { title => $title, scale => $scale, columns => \@columns, rows => \@rows };
}

# "SellingAndMarketingExpense" as "selling_and_marketing_expense".
sub snake {
    my ($s) = @_;
    $s =~ s/^[a-z-]+://;
    $s =~ s/([a-z0-9])([A-Z])/$1_$2/g;
    $s =~ s/([A-Z]+)([A-Z][a-z])/$1_$2/g;
    return lc $s;
}

# A row's field: its item's name, else its element's; [field, item or undef].
sub field {
    my ($element) = @_;
    my $item = Elements::item_of($element);
    return [snake($item // $element), $item];
}

# Per share figures and share counts aren't dollars: left to the items'
# own sources (the cover, the notes).
sub dollars { $_[0] !~ /PerShare|SharesOutstanding|ShareOutstanding|NumberOfShares/ }

# Whether a form is a year's report (a 10-K; a foreign issuer's 20-F, or
# its amendment, which may restate it: IREN's in US GAAP) or an interim one
# (a 10-Q; a foreign issuer's 6-K, where it carries XBRL statements).
sub annual { $_[0] =~ m{^(10-K|20-F(/A)?)$} }
sub interim { $_[0] =~ m{^(10-Q|6-K(/A)?)$} }

# A filing's period end from its cover page (R1's Document Period End
# Date), for a 6-K, which EDGAR's list often leaves undated.
sub cover_day {
    my ($acc) = @_;
    open my $h, '<', "$acc/R1.htm" or return;
    my $html = do { local $/; <$h> };
    my ($m, $d, $y) = $html =~ /Document Period End Date.*?<td[^>]*>\s*([A-Z][a-z]{2})[a-z]*\.?\s+(\d{1,2}),\s+(\d{4})/s or return;
    my %n; @n{qw(Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec)} = 1 .. 12;
    return sprintf '%04d-%02d-%02d', $y, $n{$m}, $d;
}

# The periodic reports (annual, interim) in a company's cache whose report
# matches $want, by period end (on or after $since): [{form, page, day}...],
# oldest first; of two for one day, the newer filing's (an amendment's).
sub filings {
    my ($dir, $want, $since) = @_;
    require JSON::PP;
    require ReportLabels;
    my %by_day;
    for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
        open my $h, '<', $json or next;
        my $j = eval { JSON::PP::decode_json(do { local $/; <$h> }) } or next;
        my $r = $j->{filings}{recent} // $j;
        for my $i (0 .. $#{$r->{form} // []}) {
            my $form = $r->{form}[$i];
            next unless annual($form) || interim($form);
            (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
            my $day = $r->{reportDate}[$i] || ($form =~ /^6-K/ ? cover_day("$dir/$acc") : undef) or next;
            next if $day lt ($since // '');
            my $page = ReportLabels::report("$dir/$acc", $want) or next;
            $by_day{$day} //= { form => $form, page => $page, day => $day };
        }
    }
    return map { $by_day{$_} } sort keys %by_day;
}

# One statement over a company's filings, by element: { statements =>
# [{date, months, values}...], fields => [...] in the latest filing's
# order, optional => {field => 1}, item_of => {field => item}, warnings }.
# FLOW: "quarter" (a 10-Q's three months, a 10-K's twelve), "ytd" (the
# year to date: of the columns ending on the latest day, the longest) or
# "pit" (the first column: a balance sheet's).
sub statement {
    my ($dir, $want, $since, $flow) = @_;
    my (@statements, @order, %seen_field, %item_of, %meta, @warnings);
    for my $f (filings($dir, $want, $since)) {
        my $p = page($f->{page});
        my @cols = @{$p->{columns}};
        my $c = 0;
        if ($flow eq 'ytd') {
            my ($latest) = sort { $b cmp $a } map { $_->[1] // '' } @cols;
            # An interim report's year to date is under twelve months: a 10-Q's
            # twelve-month column is the trailing year (Amazon's cash flows).
            my $under = interim($f->{form}) ? 12 : 13;
            ($c) = sort { $cols[$b][0] <=> $cols[$a][0] || $a <=> $b } grep { ($cols[$_][1] // '') eq $latest && $cols[$_][0] < $under } 0 .. $#cols;
            $c //= 0;
        } elsif ($flow eq 'quarter') {
            my $months = annual($f->{form}) ? 12 : 3;
            ($c) = grep { $cols[$_][0] == $months } 0 .. $#cols;
            defined $c or do { push @warnings, "$f->{day} $f->{form}: no $months months column"; next };
        } elsif ($flow eq 'prior') {
            # The year before's column, as this filing presents it: a quarter
            # recast in its new lines (Microsoft's revenue by offering since
            # September 2026 restates its September 2025 quarter).
            # The latest but one (a 10-K's three years: the middle one).
            my $months = annual($f->{form}) ? 12 : 3;
            my @same = sort { ($cols[$b][1] // '') cmp ($cols[$a][1] // '') } grep { $cols[$_][0] == $months } 0 .. $#cols;
            @same >= 2 or do { push @warnings, "$f->{day} $f->{form}: no prior $months months column"; next };
            $c = $same[1];
        }
        my $col = $cols[$c] or do { push @warnings, "$f->{day}: no columns"; next };
        my $months = $flow eq 'pit' ? 0 : $col->[0] || (annual($f->{form}) ? 12 : 3);
        my (%values, %count);
        # Two elements of one item on a page (Robinhood's "Transaction-based
        # revenues" and "Total net revenues", both revenue): a statement
        # prints the parts before their total, so the last of them is the
        # item's, the others their elements'.
        my %item_element;
        for my $row (grep { !defined $_->[3] } @{$p->{rows}}) {
            my $item = Elements::item_of($row->[0]) or next;
            $item_element{$item} = $row->[0];
        }
        for my $row (@{$p->{rows}}) {
            my ($element, $label, $figures, $member) = @$row;
            next unless dollars($element);
            my ($name, $item) = @{field($element)};
            if ($item && !defined $member && $item_element{$item} ne $element) {
                # Not the item's line: named by its element; or, where that
                # is the item's own field's name (Oracle's "Total Oracle
                # stockholders' equity" beside its "Total equity", both
                # equity's elements), by its wording, so the item's line
                # keeps the name and the item.
                my $own = field($item_element{$item})->[0];
                $name = snake($element);
                $name = snake(join '', map { ucfirst lc } split /\W+/, $label) if $name eq $own;
                $item = undef;
            }
            # A member's line: the element's name and the member's; the
            # item is the whole's, not a member's.
            if (defined $member) { $name .= '_' . snake($member); $item = undef }
            # Another line of the same (a balance's other end: the cash at
            # the period's start, then its end), by its wording.
            my $first = !$count{$name}++;
            $name .= '_' . snake(join '', map { ucfirst lc } split /\W+/, $label) unless $first;
            my $v = $figures->[$c];
            next unless defined $v;
            # As printed: a page shows a figure as the filer presents it (a
            # "negated label" flips it), which the page itself doesn't mark;
            # the XBRL instance's facts carry the element's own sign.
            # The page's scale is its dollars': not a percentage's, nor a
            # count's (a number of segments).
            $values{$name} = $element =~ /Percent|NumberOf/i ? $v : $v * $p->{scale};
            # What the field is, as data (crate::lines): its element, its
            # member and its wording, the first filing's that had it.
            $meta{$name} //= [$element, $member, $label];
            $item_of{$name} = $item if $item && $first;
            push @order, $name unless $seen_field{$name}++;
        }
        push @statements, { date => $col->[1] // $f->{day}, months => $months, values => \%values };
    }
    my %rank;
    my @latest = @statements ? grep { exists $statements[-1]{values}{$_} } @order : ();
    @rank{@latest} = 0 .. $#latest;
    my @fields = sort { ($rank{$a} // 1e6) <=> ($rank{$b} // 1e6) } @order;
    my %optional = map { my $f = $_; ($f => (grep { !exists $_->{values}{$f} } @statements) ? 1 : 0) } @fields;
    return { statements => \@statements, fields => \@fields, optional => \%optional, item_of => \%item_of, meta => \%meta, warnings => \@warnings };
}

my %period = (3 => 'ThreeMonths', 6 => 'SixMonths', 9 => 'NineMonths', 12 => 'TwelveMonths');

sub rust_number {
    my ($v) = @_;
    # A fraction (a percentage's, 0.24) as it is; dollars and counts whole.
    if (abs($v) < 1e3 && abs($v - sprintf('%.0f', $v)) > 1e-9) {
        (my $f = sprintf('%.6f', $v)) =~ s/0+$//;
        return $f;
    }
    my $s = sprintf '%.0f', abs $v;
    1 while $s =~ s/^(\d+)(\d{3})/$1_$2/;
    return ($v < 0 ? '-' : '') . "$s.0";
}

# A statement's struct and its impl_reported! (the fields that are items), as Rust.
sub rust_struct {
    my ($s, $struct, $flow) = @_;
    my $out = "#[derive(Clone, Copy, Debug, PartialEq)]\npub struct $struct {\n    pub date: NaiveDate,\n";
    $out .= "    pub p: Period,\n" unless $flow eq 'pit';
    $out .= "    pub $_: " . ($s->{optional}{$_} ? 'Option<f64>' : 'f64') . ",\n" for @{$s->{fields}};
    $out .= "}\n\ncrate::impl_reported! {\n    $struct,\n    [\n";
    my %used;
    for my $f (grep { $s->{item_of}{$_} } @{$s->{fields}}) {
        next if $used{$s->{item_of}{$f}}++;
        $out .= sprintf "        %s => %s %s,\n", $s->{item_of}{$f}, ($s->{optional}{$f} ? 'option' : 'field'), $f;
    }
    $out .= "    ]\n}\n";
    # Its fields as data (crate::lines): each one's element, member and
    # wording beside its value, for code that asks by element and member
    # (a segment's revenue) rather than by a field's name.
    my $q = sub { my $t = shift // ''; $t =~ s/(["\\])/\\$1/g; qq("$t") };
    $out .= "\nimpl crate::lines::Lines for $struct {\n"
          . "    fn date(&self) -> NaiveDate { self.date }\n"
          . "    fn period(&self) -> Period { " . ($flow eq 'pit' ? 'Period::PointInTime' : 'self.p') . " }\n"
          . "    fn lines(&self) -> Vec<crate::lines::Line> {\n"
          . "        let mut v = Vec::new();\n";
    for my $f (@{$s->{fields}}) {
        my ($element, $member, $label) = @{$s->{meta}{$f} // [$f, undef, $f]};
        $out .= sprintf "        crate::lines::push(&mut v, %s, %s, %s, Option::<f64>::from(self.%s));\n",
                        $q->($element), (defined $member ? 'Some(' . $q->($member) . ')' : 'None'), $q->($label), $f;
    }
    return $out . "        v\n    }\n}\n";
}

# A statement's literals, oldest first, as filed.rs's function.
sub rust_literals {
    my ($s, $struct, $fn, $flow) = @_;
    my $out = "/// Each filing's $struct, oldest first, by element (perl/elemental.pl).\n"
            . "pub fn $fn() -> &'static [$struct] {\n    static ALL: &[$struct] = &[\n";
    for my $st (@{$s->{statements}}) {
        my ($y, $m, $d) = split /-/, $st->{date};
        $out .= sprintf "        %s {\n            date: chrono::NaiveDate::from_ymd_opt(%d, %d, %d).unwrap(),\n", $struct, $y, $m, $d;
        $out .= sprintf "            p: crate::Period::%s,\n", $period{$st->{months}} unless $flow eq 'pit';
        for my $f (@{$s->{fields}}) {
            my $v = $st->{values}{$f};
            my $lit = defined $v ? rust_number($v) : 'None';
            $lit = "Some($lit)" if $s->{optional}{$f} && defined $v;
            $out .= "            $f: $lit,\n";
        }
        $out .= "        },\n";
    }
    return $out . "    ];\n    ALL\n}\n";
}

1;

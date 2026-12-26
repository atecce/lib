package Statement;
# A statement read from a filing's text by a declarative spec, written as
# a Rust struct literal: the ground statement.pl (one filing) and
# literals.pl (a ticker's every filing) share.
#
# A spec (lib's companies/<ticker>/<statement>.spec):
#
#     struct  BalanceSheet                    the struct
#     from    ^Cash and cash equivalents$     the statement's first row
#     to      ^Total liabilities and equity$  its last
#     scale   auto                            the figures' unit: a number, or
#                                             "auto", the filing's own ("in
#                                             thousands", "in millions")
#     has     ^Cost of revenue$               a row the statement must have (a
#                                             table of selected data can run
#                                             from its first row to its last too)
#     noheader \bQuarter\b                    a table with a row above its first
#                                             that matches isn't it
#     period  p                               a flow's period field, if any
#     const   ticker: Ticker::new("NVDA")     a field every literal has, as written
#     end     first                           the first row "to" matches ends it
#                                             (two tables printed as one)
#     headings yes                            a row without figures heads those
#                                             under it: "Americas: Net sales"
#     columns yes                             the first row heads the columns:
#                                             "Americas: Net sales" across
#     form    8-K                             the filings read: the 10-Qs and
#                                             10-Ks (by default), or the 8-Ks
#                                             reporting results (item 2.02),
#                                             each exhibit 99 tried
#     column  3                               the figure's cell, 1 the first;
#                                             -2 the second from the end
#     notes*  ^\d.*Notes Due \d{4}$           a list: each row matched, its label
#                                             and figure
#     header  [Ll]ease                        a table is it only with a row
#                                             above its first that matches
#     follows Share-based compensation        a table is it only where the table
#                                             just before has a row that matches
#     yearrows yes                            a bare year ("2028") is a row's
#                                             label (a maturity table), not an
#                                             unlabeled total
#     cash_and_cash_equivalents   ^Cash and cash equivalents$
#     restricted_cash?            ^Restricted cash$
#
# Each field: the rows whose labels match, added ("+"), or of alternatives
# ("||"), the first that matches a row ("^Other, net$ || ^Other income,
# net$": a subtotal only where its parts aren't shown); a field no row
# matches is 0.0. A label repeated in a statement (Tesla's "Automotive
# sales", under revenues and under cost of revenues) takes its first match
# with "@1", its last with "@-1": "^Automotive sales$@-1". A field named
# with a "?" is an Option: Some where a row
# matches, None where the filing has no such line (it folds it into
# another). Figures as filed: "(1,234)" negative, "—" nothing.
#
# A spec can define its struct, not only fill it (definition, below):
#
#     /// Its consolidated balance sheet.     the struct's doc comment: "///"
#     struct  BalanceSheet                    lines just before "struct"
#     define  yes                             the struct is the spec's, in the
#                                             generated file (no "use super::")
#     derive  Clone, Copy, Debug, PartialEq   its derives, if any
#
#     /// Deferred revenue, current.          a field's doc comment: "///" lines
#     deferred_revenue?   DeferredRevenue@1   just before it ("#" lines between
#                                             are the spec's own, not carried)
#     // Lines of some years only: ...        a plain comment, carried as one
#                                             (a note on the fields after it)
#
# A blank line between two fields is one in the struct: its fields in
# groups, the date and period a group of their own.
use strict; use warnings;
use FindBin;
use lib $FindBin::Bin;
use Patterns;
use Items;
use Tables;

sub spec {
    my $path = shift;
    # Its own $_: a caller's may be an alias (a map over the spec paths).
    local $_;
    my (%set, @fields, @consts);
    # The comments ("///", "//") waiting for the field or struct after
    # them; whether a blank line came before them, among the fields.
    my (@doc, $blank);
    my (%doc, %blank);
    open my $s, '<', $path or die "$path: $!\n";
    while (<$s>) {
        if (m{^\s*(//.*?)\s*$}) { push @doc, $1; next }
        if (/^\s*$/) { $blank = 1 if @fields; next }
        # A comment starts a line or follows a space: a label's "&#174;"
        # (Apple's "iPhone®") is in its regex.
        s/(?:^|\s)#.*//; s/\s+$//; next unless /\S/;
        my ($key, $rest) = /^(\S+)\s+(.*)$/ or die "$path: $_\n";
        if ($key =~ /^(struct|from|to|scale|period|fn|flow|end|headings|columns|column|form|carry|yearrows|define|derive|const|has|noheader|header|follows)$/) {
            if ($key eq 'struct') { $set{doc} = [@doc]; @doc = () }
            die "$path: a comment before \"$key\", not a field\n" if @doc;
            $blank = 0;
        }
        if ($key =~ /^(struct|from|to|scale|period|fn|flow|end|headings|columns|column|form|carry|yearrows|define|derive)$/) { $set{$key} = $rest; next }
        if ($key eq 'const') { push @consts, $rest; next }
        if ($key eq 'has') { push @{$set{has}}, $rest; next }
        if ($key eq 'noheader') { push @{$set{noheader}}, $rest; next }
        if ($key eq 'header') { push @{$set{header}}, $rest; next }
        if ($key eq 'follows') { push @{$set{follows}}, $rest; next }
        # Alternatives ("||"), the first with a matching row read; each the
        # rows it adds ("+").
        # "!negative" after the rows: an expense the struct keeps negative,
        # whether the filing prints it in parentheses or not.
        # "!scale N" after the rows: this field's own unit, where a table
        # mixes them (an earnings-per-share table: dollars in millions,
        # shares in thousands, per-share figures as written: "!scale 1").
        # "!column N" after the rows: this field's own cell, where a row
        # carries several figures of a period (an intangibles table's gross,
        # accumulated amortization and net: "!column 1", "!column 2",
        # "!column 3"). Either order with "!scale".
        my ($own_scale, $own_column);
        while ($rest =~ s/\s+!(scale|column)\s+(-?\d+)$//) { $1 eq 'scale' ? ($own_scale = $2) : ($own_column = $2) }
        # "!percent": a figure printed with its percent sign ("39.9%"), the
        # sign dropped (without it, such a cell reads as nothing).
        my $percent = $rest =~ s/\s+!percent$//;
        my $negative = $rest =~ s/\s+!negative$//;
        push @fields, [$key, [map { [map { item_term($_) } split /\s+\+\s+/] } split /\s+\|\|\s+/, $rest], $negative, $own_scale, $own_column, $percent];
        ($doc{$key}, $blank{$key}) = ([@doc], $blank);
        @doc = (); $blank = 0;
    }
    die "$path: a comment after the last field\n" if @doc;
    return { %set, fields => \@fields, consts => \@consts, field_doc => \%doc, field_blank => \%blank };
}

# A term naming an item (lib's equities::item: "Inventories",
# "DeferredRevenue@1", "ShortTermDebt@1/2", either side of an "if") as its
# label's regex (Items.pm), the "@" kept; any other term as it is.
sub item_term {
    my ($term) = @_;
    my $resolve = sub {
        my ($t) = @_;
        my ($name, $at) = $t =~ m{^([A-Z][A-Za-z0-9]+)((?:@-?\d+(?:/\d+)?)?)$} or return $t;
        my $label = Items::label($name) // die "no label for item $name\n";
        return "$label$at";
    };
    return $term =~ /^(.*?)\s+if\s+(.*)$/ ? $resolve->($1) . ' if ' . $resolve->($2) : $resolve->($term);
}

# The statement's rows in a filing: in the first table that has its first
# row and, after it, a row its last matches, the rows from the first to the
# last such (a statement's supplemental lines follow its total in some
# filings and stand apart in others); and the filing's scale.
sub rows {
    my ($spec, $file) = @_;
    my @statement;
    # A statement begun in one table and not ended there (a page break
    # between its parts) goes on in the next: its rows so far, carried.
    my @carried;
    # The table before this one, for "follows".
    my $previous = '';
    for my $table (split /\n\n/, Tables::file($file)) {
        my $before = $previous;
        $previous = $table;
        my @rows = map { [split /\t/] } split /\n/, $table;
        # A total printed without a label (Berkshire's before 2021: a bare
        # "788,482  707,794") is labeled "Total".
        # "yearrows yes": a bare year ("2028") heads its row, a maturity
        # table's ("2028  810"), not an unlabeled total.
        my $years = ($spec->{yearrows} // '') eq 'yes';
        for my $r (@rows) {
            next if $years && ($r->[0] // '') =~ /^(19|20)\d\d$/;
            unshift @$r, 'Total' if ($r->[0] // '') =~ Patterns::pattern('figure');
        }
        my ($in, @run) = (@carried ? 1 : 0, @carried);
        @carried = ();
        for my $r (@rows) {
            $in ||= $r->[0] =~ /$spec->{from}/;
            next unless $in;
            push @run, $r;
            @statement = @run if $r->[0] =~ /$spec->{to}/;
            # "end first": the first such row ends it (Apple's 2012 tables
            # put net sales by segment and by product, each with its
            # total, in one).
            last if @statement && ($spec->{end} // '') eq 'first';
        }
        # "carry": begun and not ended, carried into the next table (a page
        # break between a statement's parts: Cloudflare's 2021 10-K's cash
        # flows). Only where a spec says: a summary table begun like a
        # statement would otherwise run on into the next.
        @carried = @run if $spec->{carry} && !@statement && @run > 10;
        # A table of percentages of revenue (its first row 100.0, as many a
        # management's discussion has) isn't the statement.
        @statement = () if @statement && ($statement[0][1] // '') =~ /^100(\.0+)?%?$/;
        # "noheader REGEX": a table with a row above its first that matches
        # isn't it (Apple's fiscal 2006 10-K prints its quarters, and its
        # restatement's adjustments, as statements of operations before
        # the year's).
        if (@statement && $spec->{noheader}) {
            my @header;
            for my $r (@rows) { last if $r->[0] =~ /$spec->{from}/; push @header, join("\t", @$r) }
            for my $no (@{$spec->{noheader}}) { @statement = () if grep { /$no/ } @header }
        }
        # "header REGEX": a table is it only with a row above its first that
        # matches (two maturity tables of the same years: "Future Minimum
        # Lease Obligations" over one, "Future Amortization Expense" over the
        # other).
        if (@statement && $spec->{header}) {
            my @header;
            for my $r (@rows) { last if $r->[0] =~ /$spec->{from}/; push @header, join("\t", @$r) }
            for my $yes (@{$spec->{header}}) { @statement = () unless grep { /$yes/ } @header }
        }
        # "follows REGEX": a table is it only where the table just before it
        # has a row that matches (a row a line, its cells tab-separated):
        # Apple's maturity tables printed without a title, one after its
        # intangible assets, another after its share-based compensation.
        if (@statement && $spec->{follows}) {
            @statement = () unless grep { my $re = $_; $before =~ /$re/m } @{$spec->{follows}};
        }
        # A table that hasn't each row the spec says the statement has isn't it.
        for my $has (@{$spec->{has} // []}) {
            @statement = () unless grep { $_->[0] =~ /$has/ } @statement;
        }
        last if @statement;
    }
    return unless @statement;
    my $scale = $spec->{scale} // 1;
    if ($scale eq 'auto') {
        open my $h, '<', $file or die "$file: $!\n";
        my $html = do { local $/; <$h> };
        my $thousands = () = $html =~ /in\s+thousands/gi;
        my $millions = () = $html =~ /in\s+millions/gi;
        $scale = $thousands > $millions ? 1000 : 1000000;
    }
    return (\@statement, $scale);
}

sub figure {
    my ($t, $scale) = @_;
    return 0 unless defined $t;
    return 0 if $t =~ /^[—–-]$/;
    my $neg = $t =~ /^\(.*\)$/;
    $t =~ s/[(),\$\s]//g;
    return 0 unless $t =~ /^-?\d+(\.\d+)?$/;
    return ($neg ? -$t : $t) * $scale;
}

# A figure as a Rust f64 literal: a whole number grouped by thousands
# ("1_234.0"); a fraction (a per-share figure, unscaled) as it is ("0.26").
sub rust {
    my ($x) = @_;
    if (abs($x - sprintf('%.0f', $x)) > 1e-9) {
        my $f = sprintf('%.10f', $x);
        $f =~ s/0+$//;
        return $f;
    }
    my $v = sprintf('%.0f', $x);
    my $neg = $v =~ s/^-//;
    $v = reverse join '_', unpack '(A3)*', reverse $v;
    return ($neg ? '-' : '') . "$v.0";
}

# "headings yes": a row without figures heads the rows under it, whose
# labels repeat under each ("Americas:", then "Net sales" and "Operating
# income"): each such row read as "Americas: Net sales", as a schedule's
# lines are (schedule_literal), the heading's colon dropped.
sub headed {
    my ($rows, $c) = @_;
    my ($heading, @out);
    for my $r (@$rows) {
        my $cell = $r->[1 + $c];
        my $figured = defined $cell && ($cell =~ Patterns::pattern('figure') || $cell =~ Patterns::pattern('dash'));
        if (!$figured && @$r == 1) { ($heading = $r->[0]) =~ s/:\s*$//; next }
        push @out, defined $heading ? ["$heading: $r->[0]", @$r[1 .. $#$r]] : $r;
    }
    return \@out;
}

# "columns yes": a table whose first row heads its columns (Apple's
# segments since 2025: "Americas", "Europe", ..., "Total" across, "Net
# sales", "Operating income/(loss)" down), the first period's only: each
# figure read as a row "Americas: Net sales", as "headings yes" reads the
# same lines printed down. Column $c of each heading isn't asked for: a
# period is a table of its own in this layout.
sub columned {
    my ($rows, $c) = @_;
    my ($head, @rest) = @$rows;
    my @headings = @$head;
    my @out;
    for my $r (@rest) {
        for my $i (0 .. $#headings) {
            my $cell = $r->[1 + $i];
            next unless defined $cell && ($cell =~ Patterns::pattern('figure') || $cell =~ Patterns::pattern('dash'));
            push @out, ["$headings[$i]: $r->[0]", $cell];
        }
    }
    return \@out;
}

# The struct a spec fills, as Rust: its doc comment, its derives, the
# filing's date, its period field, its consts (each of the type its value
# is built by: "crate::Ticker::new(...)", a crate::Ticker), then a field
# per spec field in the spec's order, each with its comments: f64, or
# Option<f64> where its name ends in "?". What the spec's literals are of,
# and so in their order.
sub definition {
    my ($spec) = @_;
    my $name = $spec->{struct};
    my $out = join '', map { "$_\n" } @{$spec->{doc} // []};
    $out .= "#[derive($spec->{derive})]\n" if $spec->{derive};
    $out .= "pub struct $name {\n    pub date: chrono::NaiveDate,\n";
    $out .= "    pub $spec->{period}: crate::Period,\n" if $spec->{period};
    for (@{$spec->{consts}}) {
        my ($field, $type) = /^(\w+):\s*((?:\w+::)*[A-Z]\w*)::\w+\(/ or die "$name: what type is \"$_\"?\n";
        $out .= "    pub $field: $type,\n";
    }
    # Fields in groups: the date and period one of their own.
    $out .= "\n" if grep { $_ } values %{$spec->{field_blank}};
    for my $f (@{$spec->{fields}}) {
        my $key = $f->[0];
        die "$name: $key, a list, has no field type here\n" if $key =~ /\*$/;
        (my $field = $key) =~ s/\?$//;
        $out .= "\n" if $spec->{field_blank}{$key};
        $out .= "    $_\n" for @{$spec->{field_doc}{$key}};
        $out .= "    pub $field: " . ($key ne $field ? 'Option<f64>' : 'f64') . ",\n";
    }
    return "$out}\n";
}

# The literal of column $c (0: the first figure column) for the day
# ("YYYY-MM-DD") and period ("ThreeMonths"; undef for a point in time),
# each line indented by $indent.
sub literal {
    my ($spec, $statement, $scale, $c, $day, $period, $indent) = @_;
    $indent //= '';
    $statement = headed($statement, $c) if ($spec->{headings} // '') eq 'yes';
    ($statement, $c) = (columned($statement, $c), 0) if ($spec->{columns} // '') eq 'yes';
    my ($y, $m, $d) = $day =~ /^(\d{4})-(\d\d)-(\d\d)$/ or die "a day: YYYY-MM-DD\n";
    my $out = "$indent$spec->{struct} {\n$indent    date: chrono::NaiveDate::from_ymd_opt($y, " . ($m + 0) . ", " . ($d + 0) . ").unwrap(),\n";
    $out .= "$indent    $spec->{period}: crate::Period::$period,\n" if $spec->{period} && $period;
    $out .= "$indent    $_,\n" for @{$spec->{consts}};
    # "column N": the figure in the row's Nth cell, not its first (a
    # table whose first columns aren't the period's); "column -N", the Nth
    # from the row's end (NVIDIA's notes: a note's amounts after its term
    # and rate, its total's alone, each this period's and then the last
    # year end's: -2 both).
    my $column = $spec->{column} // 1;
    for my $f (@{$spec->{fields}}) {
        my ($name, $res, $negative, $own_scale, $own_column, $percent) = @$f;
        my $scale = $own_scale // $scale;
        my $col = $own_column // $column;
        my $cell = sub {
            my ($r) = @_;
            my $v = $col < 0 ? $r->[@$r + $col - $c] : $r->[$col + $c];
            $v =~ s/\s*%$// if $percent && defined $v;
            return $v;
        };
        # "field*": a list, every row its regexes match, each as a label and
        # its figure: &[("3.20% Notes Due 2026", 1_000_000_000.0), ...] (a
        # table whose rows come and go: a company's notes outstanding).
        if ($name =~ s/\*$//) {
            my @rows = grep { my $r = $_; grep { my $re = $_; $r->[0] =~ /$re/ } map { @$_ } @$res } @$statement;
            my @pairs = map { '("' . label($_->[0]) . '", ' . rust(figure($cell->($_), $scale)) . ')' } @rows;
            $out .= "$indent    $name: &[" . join(', ', @pairs) . "],\n";
            next;
        }
        my $optional = $name =~ s/\?$//r ne $name;
        (my $field = $name) =~ s/\?$//;
        my ($sum, $found) = (0, 0);
        for my $alternative (@$res) {
            for my $term (@$alternative) {
                # "ROW ~ CAPTURE": the figure is in the row's label, not its
                # cells (Goldman's shares outstanding: "... 288,604,588 and
                # 296,476,742 shares outstanding"), the column's capture group,
                # as written, unscaled.
                if ($term =~ /^(.*?)\s+~\s+(.*)$/) {
                    my ($re, $capture) = ($1, $2);
                    # "RE@n ~ CAPTURE": the nth such row only (an equity
                    # statement's row repeated each quarter: the first).
                    my $nth = $re =~ s/@(-?\d+)$// ? $1 : undef;
                    my @rows = grep { $_->[0] =~ /$re/ } @$statement;
                    if (defined $nth) { my $i = $nth > 0 ? $nth - 1 : @rows + $nth; @rows = $i >= 0 && $i < @rows ? ($rows[$i]) : () }
                    for my $r (@rows) {
                        my @g = $r->[0] =~ /$capture/ or next;
                        my $v = $g[$c] // next;
                        $v =~ s/,//g;
                        $sum += $v; $found++;
                    }
                    next;
                }
                # "RE@n/m": the nth match only where there are m (a label
                # filed twice, current and not, in some layouts and once in
                # others).
                # "RE if OTHER": the term counts only where a row matches
                # OTHER too (Tesla's one "Restricted cash" is current beside
                # a "Restricted cash, net of current portion", and is the
                # non-current where it stands alone).
                # (A copy: $term aliases the spec's own term.)
                my ($expr, $if) = $term =~ /^(.*?)\s+if\s+(.*)$/ ? ($1, $2) : ($term, undef);
                next if defined $if && !grep { $_->[0] =~ /$if/ } @$statement;
                my ($re, $nth, $of) = $expr =~ m{^(.*)@(-?\d+)/(\d+)$} ? ($1, $2, $3)
                    : $expr =~ /^(.*)@(-?\d+)$/ ? ($1, $2, undef) : ($expr, undef, undef);
                my @matches = grep { $_->[0] =~ /$re/ } @$statement;
                @matches = () if defined $of && @matches != $of;
                # The nth match, if there's one (an empty list has no -1st).
                if (defined $nth) { my $i = $nth > 0 ? $nth - 1 : @matches + $nth; @matches = $i >= 0 && $i < @matches ? ($matches[$i]) : () }
                for my $r (@matches) { $sum += figure($cell->($r), $scale); $found++ }
            }
            last if $found;
        }
        # A field the struct requires that no row reads: written 0, which
        # can't be told from a 0 filed; said, so a field missing from
        # some filings can be made an Option.
        warn "$day absent: $spec->{struct}.$field\n" if !$optional && !$found;
        my $value = rust($negative ? -abs($sum) : $sum);
        $out .= "$indent    $field: " . ($optional ? ($found ? "Some($value)" : "None") : $value) . ",\n";
    }
    return "$out$indent}";
}

1;

package Statement;

# A schedules spec (companies/<ticker>/schedules.spec): blocks, each a
# schedule, its lines as filed:
#
#     schedule  inventories          its name
#     from      ^Raw materials$      its first row
#     to        ^Total$              its last (the last such in its table)
#     has       ^Work in process$    rows it must have
#     column    1                    which figure: the first by default (a
#                                    table whose first columns aren't
#                                    figures, rates or terms, says)
#     period    pit                  pit (a point in time), quarter (a 10-Q's
#                                    three months) or ytd (the year to date)
#     scale     auto
sub schedules {
    my $path = shift;
    local $_;
    my (@blocks, $b);
    open my $s, '<', $path or die "$path: $!\n";
    while (<$s>) {
        # A comment starts a line or follows a space: a label's "&#174;"
        # (Apple's "iPhone®") is in its regex.
        s/(?:^|\s)#.*//; s/\s+$//; next unless /\S/;
        my ($key, $rest) = /^(\S+)\s+(.*)$/ or die "$path: $_\n";
        if ($key eq 'schedule') { push @blocks, $b = { name => $rest, column => 1, period => 'pit', scale => 'auto' }; next }
        die "$path: $key before a schedule\n" unless $b;
        if ($key eq 'has') { push @{$b->{has}}, $rest } else { $b->{$key} = $rest }
    }
    return @blocks;
}

# A row's label for Rust: its footnote marks dropped, quotes escaped.
sub label {
    my $l = shift;
    $l =~ s/(\s*\(\d+\))+$//; $l =~ s/&#\d+;//g;
    $l =~ s/\\/\\\\/g; $l =~ s/"/\\"/g;
    return $l;
}

sub schedule_literal {
    my ($b, $rows, $scale, $day, $period, $indent) = @_;
    my ($y, $m, $d) = $day =~ /^(\d{4})-(\d\d)-(\d\d)$/;
    my $out = "${indent}crate::schedule::Schedule {\n$indent    name: \"$b->{name}\",\n"
        . "$indent    date: chrono::NaiveDate::from_ymd_opt($y, " . ($m + 0) . ", " . ($d + 0) . ").unwrap(),\n"
        . "$indent    period: " . ($period ? "Some(crate::Period::$period)" : "None") . ",\n$indent    lines: &[\n";
    my $heading;
    for my $r (@$rows) {
        # "capture REGEX": the figure is in the label, the regex's first
        # group, as written ("Cash dividends declared and paid ($0.25 per
        # common share)"): the first row whose label has it.
        if (defined $b->{capture}) {
            my ($v) = $r->[0] =~ /$b->{capture}/ or next;
            $out .= "$indent        (\"" . label($r->[0]) . "\", " . rust($v) . "),\n";
            last;
        }
        my $cell = $r->[$b->{column}];
        my $figured = defined $cell && ($cell =~ Patterns::pattern('figure') || $cell =~ Patterns::pattern('dash'));
        # "headings yes": a row without figures heads the rows under it,
        # whose labels repeat under each ("Americas:" then "Net sales"):
        # each line is labeled "Americas: Net sales".
        if (($b->{headings} // '') eq 'yes' && !$figured && @$r == 1) {
            ($heading = $r->[0]) =~ s/:\s*$//;
            next;
        }
        next unless $figured;
        my $name = defined $heading && ($b->{headings} // '') eq 'yes' ? "$heading: $r->[0]" : $r->[0];
        $out .= "$indent        (\"" . label($name) . "\", " . rust(figure($cell, $scale)) . "),\n";
    }
    return undef if $out !~ /\(\"/;
    return "$out$indent    ],\n$indent}";
}

1;

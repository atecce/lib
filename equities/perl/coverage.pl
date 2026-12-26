#!/usr/bin/perl
# coverage.pl [--since DAY] [--all] CIK-DIRECTORY SPEC...: how much of a
# company's 10-Ks and 10-Qs its specs read. Each table of figures in each
# filing's main document (tables.pl's) is read when a spec's "from" and
# "to" and each of its "has" match rows of it (as Statement::rows finds a
# statement), and unread otherwise. The unread are grouped by family: their
# first three labels, footnote marks, dates and figures out, lowercased.
#
# Prints the counts ("filings N, tables N, read N, layout N, unread N in F
# families"),
# then a line a family, the most filings first: "FILINGS<TAB>FIRST LAST
# <TAB>LABELS"; the families in a single filing only with --all. What's
# left to type, and in what order.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use JSON::PP;
use Statement;
use Patterns;
use Tables;

my ($since, $all) = ('', 0);
while (@ARGV && $ARGV[0] =~ /^--/) {
    my $flag = shift;
    if ($flag eq '--since') { $since = shift // die "--since needs a day\n" }
    elsif ($flag eq '--all') { $all = 1 }
    else { die "no flag $flag\n" }
}
my ($dir, @specs) = @ARGV;
die "usage: coverage.pl [--since DAY] [--all] CIK-DIRECTORY SPEC...\n" unless $dir && @specs;

# The specs of 10-Ks and 10-Qs tables: those with a first and a last row
# (not a results 8-K's).
my @read = grep { $_->{from} && $_->{to} && !$_->{form} } map { Statement::spec($_) } @specs;

# Each report date's 10-K or 10-Q main document, as cached.
my %by_day;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{$r->{form} // []}) {
        next unless $r->{form}[$i] =~ /^10-[KQ]$/;
        my $day = $r->{reportDate}[$i] or next;
        next if $day lt $since;
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        my $path = "$dir/$acc/$r->{primaryDocument}[$i]";
        $by_day{$day} //= $path if -f $path && $path =~ /\.html?$/i;
    }
}

my $figure = Patterns::pattern('figure');
# A table's family: its first three meaningful labels of rows with a
# figure. Not meaningful: a bare total (a figure printed without a label),
# dashes, a unit caption ("(dollars in millions)"), a 10-K's item index
# ("item 1a": its figures are page numbers). A table with none is layout.
sub family {
    my @labels;
    for my $r (@_) {
        next unless grep { defined && /$figure/ } @$r[1 .. $#$r];
        (my $l = lc($r->[0] // '')) =~ s/\(\d\)|\*+|&#\w+;//g;
        $l =~ s/\b(january|february|march|april|may|june|july|august|september|october|november|december)\b[\s\d,]*//g;
        $l =~ s/\$?[\d,.]+%?//g; $l =~ s/\s+/ /g; $l =~ s/^ | $//g;
        next unless length $l;
        next if $l =~ /^(total|(?:-|\xE2\x80\x94|\xE2\x80\x93| )+|\(.*\)|item( \w+)?|part \w+)$/;
        push @labels, $l;
        last if @labels == 3;
    }
    return join ' | ', @labels;
}
sub matches {
    my ($spec, $rows, $before) = @_;
    # "follows": the table before must have a row that matches (Statement::rows').
    for my $re (@{$spec->{follows} // []}) { return 0 unless ($before // '') =~ /$re/m }
    my ($from) = grep { $rows->[$_][0] =~ /$spec->{from}/ } 0 .. $#$rows;
    return 0 unless defined $from;
    return 0 unless grep { $_->[0] =~ /$spec->{to}/ } @$rows[$from .. $#$rows];
    for my $has (@{$spec->{has} // []}) { return 0 unless grep { $_->[0] =~ /$has/ } @$rows }
    # "noheader": a row above the first that matches rules the table out.
    for my $no (@{$spec->{noheader} // []}) {
        return 0 if grep { join("\t", @$_) =~ /$no/ } @$rows[0 .. $from - 1];
    }
    # "header": a row above the first must match, each (Statement::rows').
    for my $yes (@{$spec->{header} // []}) {
        return 0 unless grep { join("\t", @$_) =~ /$yes/ } @$rows[0 .. $from - 1];
    }
    return 1;
}

my ($tables, $read, $layout, %families) = (0, 0, 0);
for my $day (sort keys %by_day) {
    my $previous = '';
    for my $table (split /\n\n/, Tables::file($by_day{$day})) {
        my $before = $previous;
        $previous = $table;
        my @rows = map { [split /\t/] } split /\n/, $table;
        $_->[0] //= '' for @rows;
        # As Statement::rows reads them for a "yearrows yes" spec: a bare
        # year ("2028  810", a maturity ladder's) heads its row rather than
        # being taken for an unlabeled total.
        my @by_year = map { [@$_] } @rows;
        for my $r (@by_year) { unshift @$r, 'Total' if $r->[0] =~ $figure && $r->[0] !~ /^(19|20)\d\d$/ }
        for my $r (@rows) { unshift @$r, 'Total' if $r->[0] =~ $figure }
        # Tables of figures: two rows with one at least (not a layout's,
        # a cover page's, an exhibit index's).
        next unless 2 <= grep { my $r = $_; grep { defined && /$figure/ } @$r[1 .. $#$r] } @rows;
        $tables++;
        if (grep { matches($_, ($_->{yearrows} // '') eq 'yes' ? \@by_year : \@rows, $before) } @read) { $read++; next }
        my $f = family(@rows);
        unless (length $f) { $layout++; next }
        my $e = $families{$f} //= { filings => {}, first => $day, last => $day };
        $e->{filings}{$day} = 1;
        $e->{last} = $day;
    }
}
my $unread = 0; $unread += keys %{$_->{filings}} for values %families;
printf "filings %d, tables %d, read %d, layout %d, unread %d in %d families\n", scalar(keys %by_day), $tables, $read, $layout, $unread, scalar(keys %families);
for my $f (sort { keys %{$families{$b}{filings}} <=> keys %{$families{$a}{filings}} || $a cmp $b } keys %families) {
    my $e = $families{$f};
    my $n = keys %{$e->{filings}};
    next if $n < 2 && !$all;
    print "$n\t$e->{first} $e->{last}\t$f\n";
}

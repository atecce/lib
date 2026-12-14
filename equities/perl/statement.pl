#!/usr/bin/perl
# statement.pl SPEC FILE.htm DATE [DATE ...]: a statement from a filing's
# HTML, as the Rust struct literal its spec names, one per DATE (each
# date a column of the statement, in the filing's order: the period
# filed, then the comparison). For known-answer tests: what a reading of
# the filing's text gives, to set against what the XBRL readers give.
#
# A spec is declarative (lib's companies/<ticker>/<statement>.spec):
#
#     struct  BalanceSheet
#     from    ^Cash and cash equivalents$     the statement's first row
#     to      ^Total liabilities and equity$  its last
#     scale   1000000                         the figures' unit, or "auto":
#                                             the filing's own ("in thousands",
#                                             "in millions"), whichever it says most
#     cash_and_cash_equivalents   ^Cash and cash equivalents$
#     prepaid_expenses_and_other_current_assets   ^Prepaid expenses and other current assets$ + ^Restricted cash$
#
# Each field: the rows whose labels match, added ("+"); a field no row
# matches is 0.0. A field named with a "?" is an Option: Some where a row
# matches, None where the filing has no such line (it folds it into
# another). Figures as filed: "(1,234)" negative, "—" nothing.
use strict; use warnings;
use FindBin;

my ($spec, $file, @dates) = @ARGV;
die "usage: statement.pl SPEC FILE.htm DATE [DATE ...]\n" unless @dates;
my (%set, @fields);
open my $s, '<', $spec or die "$spec: $!\n";
while (<$s>) {
    s/#.*//; s/\s+$//; next unless /\S/;
    my ($key, $rest) = /^(\S+)\s+(.*)$/ or die "$spec: $_\n";
    if ($key =~ /^(struct|from|to|scale)$/) { $set{$key} = $rest; next }
    push @fields, [$key, [split /\s+\+\s+/, $rest]];
}
my @rows = map { [split /\t/] } split /\n/, `"$FindBin::Bin/tables.pl" "$file"`;
# The statement: from its first row to its last, the first such run.
my ($in, @statement) = (0);
for my $r (@rows) {
    $in ||= $r->[0] =~ /$set{from}/;
    next unless $in;
    push @statement, $r;
    last if $r->[0] =~ /$set{to}/;
}
die "$file: no statement from /$set{from}/ to /$set{to}/\n" unless @statement;
if (($set{scale} // '') eq 'auto') {
    open my $h, '<', $file or die "$file: $!\n";
    my $html = do { local $/; <$h> };
    my $thousands = () = $html =~ /in\s+thousands/gi;
    my $millions = () = $html =~ /in\s+millions/gi;
    $set{scale} = $thousands > $millions ? 1000 : 1000000;
}
sub figure {
    my $t = shift // return 0;
    return 0 if $t =~ /^[—–-]$/;
    my $neg = $t =~ /^\(.*\)$/;
    $t =~ s/[(),\$\s]//g;
    return 0 unless $t =~ /^-?\d+(\.\d+)?$/;
    return ($neg ? -$t : $t) * ($set{scale} // 1);
}
sub rust { my $v = sprintf('%.0f', shift); my $neg = $v =~ s/^-//; $v = reverse join '_', unpack '(A3)*', reverse $v; ($neg ? '-' : '') . "$v.0" }
for my $c (0 .. $#dates) {
    my ($y, $m, $d) = $dates[$c] =~ /^(\d{4})-(\d\d)-(\d\d)$/ or die "a date: YYYY-MM-DD\n";
    print "$set{struct} {\n    date: chrono::NaiveDate::from_ymd_opt($y, ", $m + 0, ", ", $d + 0, ").unwrap(),\n";
    for my $f (@fields) {
        my ($name, $res) = @$f;
        my $optional = $name =~ s/\?$//;
        my ($sum, $found) = (0, 0);
        for my $re (@$res) {
            for my $r (grep { $_->[0] =~ /$re/ } @statement) { $sum += figure($r->[1 + $c]); $found++ }
        }
        my $value = rust($sum);
        print "    $name: ", ($optional ? ($found ? "Some($value)" : "None") : $value), ",\n";
    }
    print "},\n";
}

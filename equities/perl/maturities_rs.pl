#!/usr/bin/perl
# maturities_rs.pl TICKER=CIK...: what each company owes, year by year, as
# it tags it in its XBRL facts (EDGAR's company facts, CACHE/CIK/
# companyfacts.json, EDGAR_CACHE or ~/optimates's), for
# src/sources/maturities_filed.rs (equities::sources::maturities): at each
# balance sheet day, a crate::disclosures::MaturityLadder a family:
#
#   debt             LongTermDebtMaturitiesRepaymentsOfPrincipal{RemainderOfFiscalYear,
#                    InNextTwelveMonths, InYearTwo..InYearFive, AfterYearFive}:
#                    principal due; no total element is tagged uniformly, so
#                    the total is the rows' sum
#   operating lease  LesseeOperatingLeaseLiabilityPayments{RemainderOfFiscalYear,
#                    DueNextTwelveMonths, DueYearTwo..DueYearFive, DueAfterYearFive},
#                    total ...PaymentsDue, the imputed interest
#                    (LesseeOperatingLeaseLiabilityUndiscountedExcessAmount) and
#                    present value (OperatingLeaseLiability)
#   finance lease    FinanceLeaseLiabilityPayments... likewise
#                    (FinanceLeaseLiabilityUndiscountedExcessAmount, FinanceLeaseLiability)
#
# A row's label is its fiscal year, the taxonomy's "year one" the fiscal
# year after the day's (after the remainder, in a 10-Q): "Remainder of
# fiscal 2027", "Fiscal 2028", ..., "Fiscal 2033 and thereafter". A fiscal
# year is named by the calendar year it ends in; its end is the company's
# 10-K days'. Each fact the latest filing's. A ladder is complete when it
# has years one to five and after five (10-Qs often tag fewer rows).
use strict;
use warnings;
use JSON::PP;

my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
my %families = (
    'debt' => { prefix => 'LongTermDebtMaturitiesRepaymentsOfPrincipal',
                rows => [qw(RemainderOfFiscalYear InNextTwelveMonths InYearTwo InYearThree InYearFour InYearFive AfterYearFive)] },
    'operating lease' => { prefix => 'LesseeOperatingLeaseLiabilityPayments',
                rows => [qw(RemainderOfFiscalYear DueNextTwelveMonths DueYearTwo DueYearThree DueYearFour DueYearFive DueAfterYearFive)],
                total => 'LesseeOperatingLeaseLiabilityPaymentsDue', interest => 'LesseeOperatingLeaseLiabilityUndiscountedExcessAmount',
                present => 'OperatingLeaseLiability' },
    'finance lease' => { prefix => 'FinanceLeaseLiabilityPayments',
                rows => [qw(RemainderOfFiscalYear DueNextTwelveMonths DueYearTwo DueYearThree DueYearFour DueYearFive DueAfterYearFive)],
                total => 'FinanceLeaseLiabilityPaymentsDue', interest => 'FinanceLeaseLiabilityUndiscountedExcessAmount',
                present => 'FinanceLeaseLiability' },
);
sub rs { my $s = shift; $s =~ s/"/\\"/g; "\"$s\"" }
sub num { sprintf '%.1f', $_[0] }

my @out;
for my $arg (@ARGV) {
    my ($ticker, $cik) = split /=/, $arg;
    my $file = "$cache/$cik/companyfacts.json";
    open my $fh, '<', $file or do { warn "$ticker: no $file\n"; next };
    my $g = do { local $/; decode_json(<$fh>) }->{facts}{'us-gaap'} // {};
    # Each element's facts by day, the latest filing's: day => [value, filed].
    my %by;
    my $facts = sub {
        my ($e) = @_;
        return $by{$e} //= do {
            my %d;
            for my $f (@{ $g->{$e}{units}{USD} // [] }) {
                next if $f->{start};   # an instant, not a duration
                my $cur = $d{ $f->{end} };
                $d{ $f->{end} } = [$f->{val}, $f->{filed}] if !$cur || $f->{filed} gt $cur->[1];
            }
            \%d;
        };
    };
    # The fiscal year's end: the month and day of its latest 10-K's days.
    my ($fy_m, $fy_d) = (12, 31);
    for my $e (keys %$g) {
        my @k = grep { ($_->{form} // '') eq '10-K' && ($_->{fp} // '') eq 'FY' } @{ $g->{$e}{units}{USD} // [] };
        next unless @k;
        my ($end) = sort { $b cmp $a } map { $_->{end} } @k;
        (undef, $fy_m, $fy_d) = split /-/, $end;
        last;
    }
    # A 52/53-week year ends near its month's end: within six days counts.
    my $fy = sub { my ($y, $m, $d) = split /-/, $_[0]; ($m < $fy_m || ($m == $fy_m && $d <= $fy_d + 6)) ? $y : $y + 1 };
    my $year_end = sub { my ($y, $m, $d) = split /-/, $_[0]; $m == $fy_m && abs($d - $fy_d) <= 6 };

    for my $kind (sort keys %families) {
        my $f = $families{$kind};
        my %days;
        for my $r (@{ $f->{rows} }) { $days{$_} = 1 for keys %{ $facts->("$f->{prefix}$r") } }
        for my $day (sort keys %days) {
            my $y = $fy->($day);
            # A 10-Q's day with no remainder row: its "next twelve months"
            # are the twelve months from the day, not a fiscal year (the
            # taxonomy's rolling reading): rows named by the month they end.
            my $rolling = !$year_end->($day) && !$facts->("$f->{prefix}$f->{rows}[0]")->{$day};
            my ($dy, $dm) = split /-/, $day;
            my (@years, $filed);
            for my $i (0 .. $#{ $f->{rows} }) {
                my $v = $facts->("$f->{prefix}$f->{rows}[$i]")->{$day} or next;
                my $label = $rolling
                    ? ($i == 6 ? sprintf('Twelve months to %d-%s and thereafter', $dy + 6, $dm) : sprintf('Twelve months to %d-%s', $dy + $i, $dm))
                    : $i == 0 ? "Remainder of fiscal $y" : $i == 6 ? "Fiscal " . ($y + 6) . " and thereafter" : "Fiscal " . ($y + $i);
                push @years, [$label, $v->[0]];
                $filed = $v->[1] if !$filed || $v->[1] gt $filed;
            }
            next unless @years;
            # A remainder at a fiscal year's end is nothing: a 10-K's ladder
            # starts at year one.
            @years = grep { !($_->[0] =~ /^Remainder/ && $year_end->($day) && $_->[1] == 0) } @years;
            my %have = map { $_->[0] => 1 } @years;
            # Complete: all seven rows but the remainder (rows one to five
            # and after five), whatever they're named.
            my $rows = grep { $_->[0] !~ /^Remainder/ } @years;
            my $complete = ($rows == 6 && (grep { $_->[0] =~ /thereafter$/ } @years)) ? 1 : 0;
            my $sum = 0; $sum += $_->[1] for @years;
            my $get = sub { my $e = shift; return undef unless $e; my $v = $facts->($e)->{$day}; $v ? $v->[0] : undef };
            my $total = $get->($f->{total}) // $sum;
            push @out, [$ticker, $kind, $day, $filed, $complete, \@years, $total, $get->($f->{interest}), $get->($f->{present})];
        }
    }
}

print "//! Generated by perl/maturities_rs.pl from EDGAR's company facts: do not edit.\n";
print "use super::maturities::Stated;\nuse crate::disclosures::MaturityLadder;\nuse chrono::NaiveDate;\n\n";
print "const fn d(y: i32, m: u32, dd: u32) -> NaiveDate { match NaiveDate::from_ymd_opt(y, m, dd) { Some(x) => x, None => panic!() } }\n\n";
print "pub static STATED: &[Stated] = &[\n";
for my $r (sort { $a->[0] cmp $b->[0] || $a->[1] cmp $b->[1] || $a->[2] cmp $b->[2] } @out) {
    my ($t, $kind, $day, $filed, $complete, $years, $total, $interest, $present) = @$r;
    my ($y, $m, $dd) = split /-/, $day; my ($fy, $fm, $fd) = split /-/, $filed;
    printf "    Stated { ticker: %s, kind: %s, filed: d(%d, %d, %d), complete: %s, ladder: MaturityLadder { date: d(%d, %d, %d), years: &[%s], total: %s, imputed_interest: %s, present_value: %s } },\n",
        rs($t), rs($kind), $fy, $fm, $fd, $complete ? 'true' : 'false', $y, $m, $dd,
        join(', ', map { '(' . rs($_->[0]) . ', ' . num($_->[1]) . ')' } @$years), num($total),
        defined $interest ? 'Some(' . num($interest) . ')' : 'None', defined $present ? 'Some(' . num($present) . ')' : 'None';
}
print "];\n";

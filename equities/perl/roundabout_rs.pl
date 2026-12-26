#!/usr/bin/perl
# roundabout_rs.pl CONTACT TICKER...: the roundaboutness registration's
# record (equities::forecasts::ROUNDABOUTNESS), as Rust literals on
# standard output: each company's latest fiscal year ending after 23
# December 2025 (its outcome, the next fiscal year, after the registration),
# from EDGAR's company-facts API (data.sec.gov/api/xbrl/companyfacts, one
# request a company, cached as CACHE/CIK/companyfacts.json for a day), as
# first filed in its 10-K:
#
#   R   commitments not yet producing at the year's end over its revenue:
#       the largest of its purchase obligations' elements, plus the largest
#       of its leases-not-yet-commenced elements (any taxonomy's: their
#       names are the companies' own), or its OtherCommitment total where
#       that's larger than the two (NVIDIA's schedule's total)
#   r   the year's interest expense over its debt at the end
#   ROE the year's net income over its average equity, capped at ±1
#
# Companies missing an input are listed on standard error with what's
# missing. CONTACT is the SEC's User-Agent ("Name email"); paced.
#
# A screen, not the record: the company-facts API leaves out dimensioned
# facts, and commitments are often tagged by category (Oracle's leases not
# yet commenced, NVIDIA's schedule), so R here is a lower bound, low most
# for the most roundabout. The registration's record reads the notes'
# pages themselves (the element reader).
use strict;
use warnings;
use JSON::PP;
use Time::Local qw(timegm);

my $contact = shift or die "usage: roundabout_rs.pl CONTACT TICKER...\n";
my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
my $registered = '2026-12-23';
my $after = '2025-12-23';
my %cik = do {
    open my $f, '<', "$cache/company_tickers.json" or die "company_tickers.json: $!\n";
    my $d = decode_json(do { local $/; <$f> });
    map { $_->{ticker} => $_->{cik_str} } values %$d;
};

sub days { my @a = split /-/, $_[0]; my @b = split /-/, $_[1]; (timegm(0,0,0,$b[2],$b[1]-1,$b[0]) - timegm(0,0,0,$a[2],$a[1]-1,$a[0])) / 86400 }

sub facts_of {
    my ($cik) = @_;
    my $f = "$cache/$cik/companyfacts.json";
    if (!-s $f || time - (stat $f)[9] > 86400) {
        mkdir "$cache/$cik";
        select undef, undef, undef, 0.2;
        # Whole or not at all: another reader of the cache never sees half.
        system('curl', '-s', '-f', '-H', "User-Agent: $contact", '-o', "$f.tmp.$$", sprintf('https://data.sec.gov/api/xbrl/companyfacts/CIK%010d.json', $cik)) == 0
            or do { unlink "$f.tmp.$$"; return };
        rename "$f.tmp.$$", $f or return;
    }
    open my $h, '<', $f or return;
    return eval { decode_json(do { local $/; <$h> }) };
}

# Every USD fact of an element (in any taxonomy) from 10-Ks: [start, end, val, filed].
sub usd {
    my ($d, $re) = @_;
    my @out;
    for my $tax (values %{ $d->{facts} // {} }) {
        for my $el (grep { /$re/ } keys %$tax) {
            for my $x (@{ $tax->{$el}{units}{USD} // [] }) {
                next unless ($x->{form} // '') =~ /^10-K/;
                push @out, [$x->{start}, $x->{end}, $x->{val}, $x->{filed}, $el];
            }
        }
    }
    return @out;
}
# A year's flow ending at END, as first filed.
sub flow { my ($f, $end) = @_; my ($x) = sort { $a->[3] cmp $b->[3] } grep { $_->[0] && $_->[1] eq $end && days($_->[0], $_->[1]) >= 350 && days($_->[0], $_->[1]) <= 380 } @$f; $x ? $x->[2] : undef }
# A level at about END (within a week), as first filed.
sub level { my ($f, $end) = @_; my ($x) = sort { $a->[3] cmp $b->[3] } grep { !$_->[0] && abs(days($_->[1], $end)) <= 7 } @$f; $x ? $x->[2] : undef }
# The largest of several elements' levels at END.
sub most { my ($f, $end) = @_; my ($m) = sort { $b <=> $a } map { $_->[2] } grep { !$_->[0] && abs(days($_->[1], $end)) <= 7 } @$f; $m }
# A family's yearly amounts summed at END, where it tags no total (Dell's
# PurchaseObligationDueInNextTwelveMonths, ...InSecondYear, ...): each
# bucket element once, as first filed.
sub buckets {
    my ($d, $family, $end) = @_;
    my %by;
    for my $x (usd($d, $family)) {
        next if $x->[0] || abs(days($x->[1], $end)) > 7 || $x->[4] !~ /(Due|BalanceOn|RemainderOfFiscalYear|FutureMinimumPayments|Thereafter|AfterYear)/;
        $by{$x->[4]} = $x if !$by{$x->[4]} || $x->[3] lt $by{$x->[4]}[3];
    }
    return undef unless %by;
    my $sum = 0; $sum += $_->[2] for values %by;
    return $sum;
}

my @rows;
for my $t (@ARGV) {
    my $cik = $cik{$t} or do { warn "$t: no CIK\n"; next };
    my $d = facts_of($cik) or do { warn "$t: no company facts\n"; next };
    my @rev = usd($d, qr/^(Revenues|RevenueFromContractWithCustomerExcludingAssessedTax)$/);
    # The latest fiscal year (a year's revenue in a 10-K) ending after the cutoff.
    my ($end) = sort { $b cmp $a } map { $_->[1] } grep { $_->[0] && days($_->[0], $_->[1]) >= 350 && $_->[1] gt $after } @rev;
    $end or do { warn "$t: no fiscal year ending after $after in a 10-K yet\n"; next };
    my ($y, $m, $dd) = split /-/, $end;
    my $year_before = sprintf '%04d-%s-%s', $y - 1, $m, $dd;
    # Each input by the elements filers use for it, the standard first.
    my $first = sub { my ($re, $how, $at) = @_; for my $r (@$re) { my $v = $how->([usd($d, $r)], $at); return $v if defined $v } undef };
    my @equity = (qr/^StockholdersEquity$/, qr/^StockholdersEquityIncludingPortionAttributableToNoncontrollingInterest$/);
    my %v = (
        revenue => flow(\@rev, $end),
        ni => $first->([qr/^NetIncomeLoss$/, qr/^ProfitLoss$/, qr/^NetIncomeLossAvailableToCommonStockholdersBasic$/], \&flow, $end),
        interest => $first->([qr/^(InterestExpense|InterestExpenseNonoperating|InterestExpenseDebt)$/, qr/^InterestAndDebtExpense$/,
                              qr/^InterestExpenseNet$/, qr/^InterestPaidNet$/], \&flow, $end),
        eq_end => $first->(\@equity, \&level, $end),
        eq_start => $first->(\@equity, \&level, $year_before),
        # Debt: its total where it states one; else long-term (with or
        # without leases, notes and loans) plus current.
        debt => $first->([qr/^LongTermDebt$/, qr/^DebtInstrumentCarryingAmount$/], \&level, $end)
                // do {
                    my $n = $first->([qr/^LongTermDebtNoncurrent$/, qr/^LongTermDebtAndCapitalLeaseObligations$/, qr/^LongTermNotesAndLoans$/,
                                      qr/^LongTermNotesPayable$/, qr/^SeniorNotesNoncurrent$/, qr/^ConvertibleNotesPayableNoncurrent$/,
                                      qr/^ConvertibleDebtNoncurrent$/, qr/^LongTermDebtAndCapitalLeaseObligationsNoncurrent$/], \&level, $end);
                    my $c = $first->([qr/^LongTermDebtCurrent$/, qr/^DebtCurrent$/, qr/^LongTermDebtAndCapitalLeaseObligationsCurrent$/,
                                      qr/^NotesPayableCurrent$/, qr/^ConvertibleDebtCurrent$/], \&level, $end);
                    defined $n ? $n + ($c // 0) : undef },
        purchases => $first->([qr/(UnrecordedUnconditionalPurchaseObligation(BalanceSheet)?Amount|^PurchaseObligation$|PurchaseCommitment(Amount)?$|UnconditionalPurchaseObligation$|^PurchaseCommitmentRemainingMinimumAmountCommitted$)/], \&most, $end)
                     // buckets($d, qr/^(PurchaseObligation|UnrecordedUnconditionalPurchaseObligation)/, $end),
        leases => most([usd($d, qr/Lease.*(NotYetCommenced|HaveNotYetCommenced|NotCommenced)|(NotYetCommenced|NotCommenced).*Lease/)], $end),
        other => most([usd($d, qr/^OtherCommitment$/)], $end) // buckets($d, qr/^OtherCommitment/, $end),
    );
    # A REIT's debt: its senior notes, secured and unsecured debt and its
    # line of credit (Digital Realty's, mostly notes).
    $v{debt} //= do { my @parts = map { level([usd($d, $_)], $end) } (qr/^SeniorNotes$/, qr/^SecuredDebt$/, qr/^UnsecuredDebt$/, qr/^LineOfCredit$/);
                      (grep { defined } @parts) ? do { my $s = 0; $s += $_ // 0 for @parts; $s } : undef }
              // level([usd($d, qr/^DebtLongtermAndShorttermCombinedAmount$/)], $end);
    # INPUTS=1: each company's inputs, whatever's missing (for a record
    # whose R is read from the notes' pages).
    warn sprintf("%s %s: %s\n", $t, $end, join(' ', map { "$_=" . (defined $v{$_} ? sprintf('%.4g', $v{$_}) : '-') } sort keys %v)) if $ENV{INPUTS};
    my @missing = grep { !defined $v{$_} } qw(revenue ni interest eq_end eq_start debt);
    my $committed = ($v{purchases} // 0) + ($v{leases} // 0);
    $committed = $v{other} if defined $v{other} && $v{other} > $committed;
    push @missing, 'commitments' unless $committed > 0;
    if (@missing) { warn "$t ($end): missing @missing\n"; next }
    next unless $v{revenue} > 0 && $v{debt} > 0;
    my $roe = $v{ni} / (($v{eq_start} + $v{eq_end}) / 2);
    $roe = $roe > 1 ? 1 : $roe < -1 ? -1 : $roe;
    push @rows, [$t, $y, $m + 0, $dd + 0, $committed / $v{revenue}, $v{interest} / $v{debt}, $roe,
                 sprintf('commitments $%.1fbn (purchases %s, leases not commenced %s%s) over revenue $%.1fbn; interest $%.0fm over debt $%.1fbn; net income $%.1fbn over average equity $%.1fbn',
                         $committed / 1e9, defined $v{purchases} ? sprintf('$%.1fbn', $v{purchases} / 1e9) : 'none', defined $v{leases} ? sprintf('$%.1fbn', $v{leases} / 1e9) : 'none',
                         defined $v{other} ? sprintf(', other $%.1fbn', $v{other} / 1e9) : '', $v{revenue} / 1e9, $v{interest} / 1e6, $v{debt} / 1e9, $v{ni} / 1e9, ($v{eq_start} + $v{eq_end}) / 2e9)];
}
for my $r (sort { $a->[0] cmp $b->[0] } @rows) {
    my ($t, $y, $m, $d, $R, $rate, $roe, $note) = @$r;
    print "    // $t: $note.\n";
    printf "    RecordedStructure { ticker: \"%s\", end: d(%d, %d, %d), roundaboutness: %.4f, rate: %.4f, roe: %.4f },\n", $t, $y, $m, $d, $R, $rate, $roe;
}

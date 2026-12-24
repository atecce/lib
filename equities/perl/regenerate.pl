#!/usr/bin/perl
# regenerate.pl [TICKER...]: every company's generated literals, from its
# specs and its cached filings (EDGAR_CACHE, by default ~/optimates's), as
# each was first generated: which specs into which file, from which day.
# Each file's warnings (a filing a spec didn't read) beside it, in
# $TMPDIR/regenerate-<ticker>-<file>.txt. Run from anywhere; prints what
# changed.
use strict;
use warnings;
use FindBin;

my $cache = $ENV{EDGAR_CACHE} // "$ENV{HOME}/optimates/data/edgar/cache";
my $companies = "$FindBin::Bin/../src/companies";
my $tmp = $ENV{TMPDIR} // '/tmp';

# ticker => [CIK, [file, since or '', specs...]...]
my %generated = (
    tsla => [1318605, ['filed.rs', '', qw(balance_sheet income_statement cash_flow_statement)],
                      ['filed_breakdowns.rs', '', qw(revenues_by_source revenues_by_region segment_results)],
                      ['inventories.rs', '', qw(inventories)], ['warranty.rs', '', qw(warranty)], ['stock_compensation.rs', '', qw(stock_compensation)],
                      ['filed_property.rs', '', qw(property)],
                      ['filed_vehicles.rs', '', qw(production deliveries production.letter deliveries.letter)],
                      ['filed_vehicles_in_prose.rs', '', '!vehicles_in_prose.pl']],
    nvda => [1045810, ['filed.rs', '', qw(balance_sheet income_statement cash_flow_statement accrued_liabilities other_long_term_liabilities deferred_revenue other_income notes)],
                      ['filed_breakdowns.rs', '', qw(revenue_by_market_platform revenue_by_region revenue_by_segment)],
                      ['dividends.rs', '2012', qw(dividends dividends_in_label)],
                      ['inventories.rs', '', qw(inventories)], ['warranty.rs', '', qw(warranty)], ['stock_compensation.rs', '', qw(stock_compensation)],
                      ['filed_property.rs', '', qw(property)],
                      # Its commitments note's schedule, by element: supply and
                      # capacity, cloud service agreements, data center leases
                      # not yet commenced, equity investments, capex.
                      ['filed_commitments.rs', '', '!elemental.pl',
                       'Commitments and Contingencies - Schedule of Future Commitments \(Details\)|FutureCommitments|future_commitments|pit']],
    aapl => [320193,  ['filed.rs', '', qw(balance_sheet income_statement cash_flow_statement)],
                      ['dividends.rs', '2012', qw(dividends)], ['warranty.rs', '', qw(warranty)], ['filed_property.rs', '', qw(property)],
                      ['filed_breakdowns.rs', '2009', qw(net_sales_by_category net_sales_by_segment segment_results segment_results_columns)]],
    gs   => [886982,  ['filed.rs', '2002-06-01', qw(balance_sheet income_statement cash_flow_statement)]],
    jpm  => [19617,   ['filed.rs', '2016-01-01', qw(income_statement balance_sheet cash_flow_statement)]],
    brk  => [1067983, ['filed.rs', '2018-12-31', qw(income_statement assets liabilities cash_flow_statement)],
                      ['filed_holdings.rs', '', qw(equity_securities_at_fair_value equity_securities_at_cost earnings_by_business)],
                      ['filed_concentrations.rs', '', '!concentrations.pl']],
    # Read by element (elemental.pl): no specs, only which reports.
    net  => [1477333, ['filed.rs', '2020-01-01', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd']],
    okta => [1660134, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd']],
    hood => [1783879, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       # Its revenue by source (options, crypto, equities, interest),
                       # a page fetch_reports.pl brings into the cache.
                       'disaggregated by revenue source|RevenueBySource|revenue_by_source|quarter']],
    # The focus companies, read by element: the three statements first.
    (map { my ($t, $cik) = @$_; ($t => [$cik, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd']]) }
         [sndk => 2023554], [intu => 896878], [twlo => 1447669], [crwd => 1535527]),
    # CoreWeave: the three statements, its debt facility by facility, its
    # interest, and its customers' shares of its revenue.
    crwv => [1769628, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       '^Debt - Schedule of Debt \(Details\)$|Debt|debt|pit',
                       '^Debt - (Schedule of Debt )?Interest Expense \(Details\)$|InterestExpense|interest_expense|quarter',
                       '^Revenue - (Schedule of Customer )?Concentration Risk \(Details\)$|CustomerConcentration|customer_concentration|quarter']],
    # The clouds' suppliers: the three statements, and the segments their
    # data center sales report in (AMD's Data Center, Broadcom's
    # semiconductor solutions, Micron's cloud memory since fiscal 2026).
    (map { my ($t, $cik, $seg) = @$_; ($t => [$cik, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       "$seg|Segments|segments|quarter"]]) }
         [amd => 2488, '^Segment Reporting( - Summary of Operations by Segment)? \(Details\)$'],
         [avgo => 1730168, '^Segment Information \(Details\)$'],
         [mu => 723125, '^Segment and Other Information( - Results by Segment)? \(Details\)$']),
    # The cloud providers: the three statements, and the segments their
    # clouds report in (pages fetch_reports.pl brings into the cache).
    # Microsoft titles its income statement "INCOME STATEMENTS", Alphabet
    # "STATEMENTS OF INCOME" (never the comprehensive one, which neither
    # pattern reaches).
    orcl => [1341439, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       # Cloud and license, hardware, services: revenue and margin.
                       '^SEGMENT INFORMATION \(Details\)$|Segments|segments|quarter',
                       # Its cloud's revenue by offering (applications, OCI)
                       # and license support, by ecosystem until fiscal 2026.
                       'REVENUES BY OFFERINGS|REVENUES BY ECOSYSTEMS?|RevenuesByOffering|revenues_by_offering|quarter',
                       # Its commitments beyond the balance sheet: leases not
                       # yet commenced, and unconditional purchase obligations.
                       '^LEASES AND OTHER COMMITMENTS Narrative \(Details\)$|LeaseCommitments|lease_commitments|pit',
                       'Unconditional Purchase and Certain Other Obligations \(Details\)|PurchaseObligations|purchase_obligations|pit']],
    msft => [789019,  ['filed.rs', '', '!elemental.pl',
                       '^income statements?$|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       # Intelligent Cloud (Azure's) among its three.
                       'Segment Revenue|SegmentRevenue|segment_revenue|quarter',
                       'Operating Income \(Loss\) by Segment|Segment Revenue and Operating Income|SegmentOperatingIncome|segment_operating_income|quarter',
                       # Its revenue by product and service: since September
                       # 2026, Azure and Microsoft 365 cloud in dollars (before,
                       # server products and cloud services, Office); and the
                       # year before as each filing recasts it.
                       '^Revenue Classified by Significant Product and Service Offerings \(Detail\)$|RevenueByOffering|revenue_by_offering|quarter',
                       '^Revenue Classified by Significant Product and Service Offerings \(Detail\)$|RevenueByOfferingPrior|revenue_by_offering_prior|prior']],
    amzn => [1018724, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       # North America, International, AWS: net sales, expenses, income.
                       'Reportable Segments and Reconciliation|Segments|segments|quarter',
                       'Property and Equipment Additions from Segments|PropertyAdditionsBySegment|property_additions_by_segment|ytd']],
    googl => [1652044, ['filed.rs', '', '!elemental.pl',
                       'statements? of income$|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       # Google Services, Google Cloud, Other Bets.
                       # Since its 2025 10-K, revenue and income on one page.
                       'Revenue by Segment|Revenue and Operating Income/Loss by Segment|SegmentRevenue|segment_revenue|quarter',
                       'Operating Income \(Loss\) by Segment|Operating Income/Loss by Segment|SegmentOperatingIncome|segment_operating_income|quarter',
                       'Capital Expenditures by Segment|CapexBySegment|capex_by_segment|ytd']],
    # SpaceX: its three statements and its revenue by segment and line
    # (Space, Connectivity, SI; launch, Starlink's consumers and enterprises,
    # advertising, AI solutions and infrastructure).
    spcx => [1181412, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|IncomeStatement|income_statements|quarter',
                       'balance sheets?|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       'Schedule of Disaggregation of Revenue|RevenueBySegment|revenue_by_segment|quarter']],
    # IREN (Iris Energy, of Sydney, until November 2024) filed as a foreign
    # issuer to fiscal 2024: 20-Fs in IFRS ("profit or loss", "financial
    # position"), then the 20-F/A restating 2024 in US GAAP, then 10-Ks.
    iren => [1878848, ['filed.rs', '', '!elemental.pl',
                       'statements? of operations|profit or loss|IncomeStatement|income_statements|quarter',
                       'balance sheets?|financial position|BalanceSheet|balance_sheets|pit',
                       'cash flows?|CashFlowStatement|cash_flow_statements|ytd',
                       # Its costs by nature: cost of revenue as electricity,
                       # employee benefits and other, each segment's; and its
                       # overhead's (wages, payroll taxes, stock pay).
                       '^Cost of revenue \(Details\)|CostOfRevenueByNature|cost_of_revenue_by_nature|quarter',
                       '^Selling, general,? and administrative expenses \(Details\)|SgaByNature|sga_by_nature|quarter']],
);
# A file whose spec is "!SCRIPT" is that script's (in this directory), from
# the company's cache directory, rather than literals.pl's; elemental.pl's
# with the day it starts from and its statements.

my @tickers = @ARGV ? @ARGV : sort keys %generated;
$generated{$_} or die "no generated files for $_\n" for @tickers;

# One generated file: written where it changed; what happened, in a line.
sub regenerate {
    my ($ticker, $cik, $file, $since, @specs) = @_;
    my @args = $specs[0] eq '!elemental.pl' ? ("$FindBin::Bin/elemental.pl", ($since ? ('--since', $since) : ()), "$cache/$cik", @specs[1 .. $#specs])
             : $specs[0] =~ /^!(.+)$/ ? ("$FindBin::Bin/$1", "$cache/$cik")
             : ("$FindBin::Bin/literals.pl", ($since ? ('--since', $since) : ()), "$cache/$cik",
                map { "$companies/$ticker/$_.spec" } @specs);
    my $path = "$companies/$ticker/$file";
    my $warnings = "$tmp/regenerate-$ticker-$file.txt";
    open my $out, '-|', join(' ', map { quotemeta } @args) . " 2>" . quotemeta($warnings) or die "$ticker $file: $!\n";
    my $text = do { local $/; <$out> };
    close $out or die "$ticker $file: failed (see $warnings)\n";
    open my $old, '<', $path or die "$path: $!\n";
    my $was = do { local $/; <$old> };
    close $old;
    return "$ticker/$file: as it was" if $text eq $was;
    open my $new, '>', $path or die "$path: $!\n";
    print $new $text;
    close $new;
    my ($before, $after) = (scalar(() = $was =~ /\n/g), scalar(() = $text =~ /\n/g));
    return "$ticker/$file: rewritten ($before lines, now $after)";
}

# Every file a job of its own, as many at once as half the machine's cores
# (REGENERATE_JOBS to say otherwise: the rest left to the CI's builds and
# whatever else runs): each file is its company's alone, so
# none waits on another. Each job's line into a file of its own; printed in
# order once all are done, the failures with them, and then the exit.
my @jobs = map { my $t = $_; my ($cik, @files) = @{$generated{$t}}; map { [$t, $cik, @$_] } @files } @tickers;
my $max = $ENV{REGENERATE_JOBS} || int((`sysctl -n hw.ncpu 2>/dev/null` + 0) / 2) || 2;
my (%running, @results);
for my $i (0 .. $#jobs) {
    if (keys %running >= $max) { my $pid = wait; delete $running{$pid} }
    my $result = "$tmp/regenerate-job-$$-$i.txt";
    $results[$i] = $result;
    my $pid = fork // die "fork: $!\n";
    if (!$pid) {
        my $line = eval { regenerate(@{$jobs[$i]}) };
        open my $r, '>', $result or exit 2;
        print $r defined $line ? "ok $line\n" : "failed $@";
        close $r;
        exit 0;
    }
    $running{$pid} = 1;
}
1 while wait != -1;
my $failed = 0;
for my $result (@results) {
    open my $r, '<', $result or do { print "a job left no result\n"; $failed++; next };
    my $line = <$r> // "failed (no line)\n";
    close $r;
    unlink $result;
    $failed++ if $line =~ s/^failed //;
    $line =~ s/^ok //;
    print $line;
}
exit($failed ? 1 : 0);

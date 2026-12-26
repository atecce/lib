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

# Each company's specs are its own: src/companies/<ticker>/generated.txt,
# tab-separated lines, "#" a comment:
#
#   cik   <TAB> 1318605
#   file  <TAB> filed.rs <TAB> since (a date or year, "-" for none) <TAB> spec...
#
# A spec is a <ticker>/<name>.spec for literals.pl; or, first, "!SCRIPT",
# that script's (in this directory), from the company's cache directory;
# for "!elemental.pl", its statements follow (title regex|Struct|module|
# period), "@statements" standing for the three statements' usual three.
# A company is added by a directory with a generated.txt: nothing here.
my @statements = ('statements? of operations|IncomeStatement|income_statements|quarter',
                  'balance sheets?|BalanceSheet|balance_sheets|pit',
                  'cash flows?|CashFlowStatement|cash_flow_statements|ytd');
my %generated;   # ticker => [CIK, [file, since or '', specs...]...]
for my $spec (sort glob "$companies/*/generated.txt") {
    my ($ticker) = $spec =~ m{/([^/]+)/generated\.txt$};
    open my $fh, '<', $spec or die "$spec: $!\n";
    my ($cik, @files);
    while (my $line = <$fh>) {
        chomp $line;
        next if $line =~ /^\s*(#|$)/;
        my ($what, @f) = split /\t/, $line;
        if ($what eq 'cik') { $cik = $f[0] }
        elsif ($what eq 'file') {
            my ($file, $since, @specs) = @f;
            push @files, [$file, $since eq '-' ? '' : $since, map { $_ eq '@statements' ? @statements : $_ } @specs];
        }
        else { die "$spec: what's \"$what\"?\n" }
    }
    close $fh;
    defined $cik && @files or die "$spec: no cik, or no file\n";
    $generated{$ticker} = [$cik, @files];
}

my @tickers = @ARGV ? @ARGV : sort keys %generated;
$generated{$_} or die "no generated files for $_\n" for @tickers;
# REGENERATE_LIST=1: the jobs, one a line, nothing run.
if ($ENV{REGENERATE_LIST}) {
    for my $t (@tickers) { my ($cik, @files) = @{ $generated{$t} }; print join("\t", $t, $cik, @$_), "\n" for @files }
    exit 0;
}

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

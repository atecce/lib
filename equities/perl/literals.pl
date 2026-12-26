#!/usr/bin/perl
# literals.pl CIK-DIRECTORY SPEC ...: a ticker's every 10-Q and 10-K, read
# by each spec (Statement.pm's format), as Rust: one function per spec
# returning the statement of each filing, oldest first, to standard output
# for the ticker's module (companies/<ticker>/filed.rs). A struct its spec
# defines ("define yes") is written first, its doc comments with it; the
# others are imported from the module (use super::...).
#
#     literals.pl --structs SPEC ...   the defined structs alone, as the
#                                      file has them: no filings read
#
# The filings come from the EDGAR cache's directory for the company
# (edgar-documents --quarterly fetches them), their forms and period ends
# from its submissions.json. A spec adds:
#
#     fn      income_statements   the function's name
#     flow    quarter             a flow's first column: "quarter" (a 10-Q's
#                                 three months: the income statement) or
#                                 "ytd" (the year to date: the cash flows)
#
# A 10-K's flows are twelve months. Each literal is the filing's first
# column: the period it was filed for, as filed.
use strict; use warnings;
use FindBin;
use lib $FindBin::Bin;
use JSON::PP;
use Statement;

# The structs the specs define ("define yes", Statement.pm's definition),
# each once, a blank line between: what the file has before its functions.
sub definitions {
    my %defined;
    my @defined = grep { ($_->{define} // '') eq 'yes' } map { Statement::spec($_) } @_;
    $defined{$_->{struct}}++ and die "$_->{struct}: defined by two specs\n" for @defined;
    return join "\n", map { Statement::definition($_) } @defined;
}

# --structs SPEC ...: only the structs the specs define, as they'd be
# written in the file; no filings needed.
if (@ARGV && $ARGV[0] eq '--structs') { shift; print definitions(@ARGV); exit 0 }

# --since YEAR or DAY: only the filings for periods ending then or later.
my $since = 0;
if (@ARGV && $ARGV[0] eq '--since') { shift; $since = shift }
my ($dir, @specs) = @ARGV;
die "usage: literals.pl [--since YEAR] CIK-DIRECTORY SPEC ...\n" unless @specs;

# The 10-Qs and 10-Ks, from every submissions file the cache holds.
my %by_day;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{$r->{form} // []}) {
        my $form = $r->{form}[$i];
        next unless $form eq '10-K' || $form eq '10-Q';
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        my $path = "$dir/$acc/$r->{primaryDocument}[$i]";
        my $day = $r->{reportDate}[$i] or next;
        next unless -f $path;
        $by_day{$day} //= { form => $form, path => $path, day => $day };
    }
}
my @filings = map { $by_day{$_} } sort keys %by_day;

# The 8-Ks reporting results (item 2.02), for a spec of "form 8-K": each
# exhibit the cache holds (not the 8-K's cover, nor its index), under the
# calendar quarter it reports, the last to end before it (a company whose
# fiscal quarters are the calendar's: Tesla's), in the order filed.
my %results;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{$r->{form} // []}) {
        next unless $r->{form}[$i] eq '8-K' && ($r->{items}[$i] // '') =~ /\b2\.02\b/;
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        opendir my $d, "$dir/$acc" or next;
        my @exhibits = sort grep { /\.htm$/ && $_ ne 'index.htm' && $_ ne $r->{primaryDocument}[$i] } readdir $d;
        closedir $d;
        my $filed = $r->{filingDate}[$i];
        # The day filed, not the report's: Tesla's Q3 2019 release reports
        # September 26th, inside the quarter it tells.
        my $day = quarter_before($filed);
        push @{$results{$day}}, map { [$filed, "$dir/$acc/$_"] } @exhibits;
    }
}
$_ = [map { $_->[1] } sort { $a->[0] cmp $b->[0] } @$_] for values %results;

# The last calendar quarter's end before a "YYYY-MM-DD".
sub quarter_before {
    my ($y, $m, $d) = split /-/, shift;
    my @ends = ([3, 31], [6, 30], [9, 30], [12, 31]);
    for my $e (reverse @ends) {
        return sprintf '%04d-%02d-%02d', $y, @$e if $m > $e->[0] || ($m == $e->[0] && $d > $e->[1]);
    }
    return sprintf '%04d-12-31', $y - 1;
}
# Each 10-Q's place in its fiscal year: the 10-Qs since the last 10-K;
# before the first 10-K (a company's first 10-Q needn't be its first
# quarter: Tesla's, after its IPO, was its second), the quarters left
# until that 10-K's year end.
my ($first_10k) = grep { $_->{form} eq '10-K' } @filings;
my $nth = 0;
for my $f (@filings) {
    if ($f->{form} eq '10-K') { $nth = 0; $f->{months} = 12; next }
    $nth++;
    $f->{months} = 3 * $nth;
    if ($first_10k && $f->{day} lt $first_10k->{day}) {
        my $quarters_left = int(days_between($f->{day}, $first_10k->{day}) / 91.3 + 0.5);
        $f->{months} = 12 - 3 * $quarters_left if $quarters_left >= 1 && $quarters_left <= 3;
    }
}

# The days from one "YYYY-MM-DD" to another.
sub days_between {
    my ($from, $to) = @_;
    require Time::Local;
    my $t = sub { my ($y, $m, $d) = split /-/, shift; Time::Local::timegm(0, 0, 12, $d, $m - 1, $y) };
    return ($t->($to) - $t->($from)) / 86400;
}
my %period = (3 => 'ThreeMonths', 6 => 'SixMonths', 9 => 'NineMonths', 12 => 'TwelveMonths');
# Each 10-Q placed in its year from every filing; only those from --since written.
@filings = grep { $_->{day} ge $since } @filings;

if (!grep { (Statement::spec($_)->{form} // '') ne '8-K' } @specs) {
    print "//! Every results 8-K's tables as filed (each quarter's first that has\n";
    print "//! them), oldest first, synthesized from the exhibits' text by lib's\n";
    print "//! perl/literals.pl and this company's specs. Generated: regenerate\n//! rather than edit.\n\n";
} else {
    print "//! Every 10-Q's and 10-K's statements as filed, oldest first, synthesized\n";
    print "//! from the filings' text by lib's perl/literals.pl and this company's\n";
    print "//! specs. Generated: regenerate rather than edit.\n\n";
}
my @statements = grep { !/schedules\.spec$/ } @specs;
my @schedule_specs = grep { /schedules\.spec$/ } @specs;
# The company's own structs, imported, but those a spec defines, written
# here; a struct named by its path (lib's shared disclosures:
# crate::disclosures::Inventories) is written as named. A struct two specs
# read (two layouts over the years) imported once.
my %imported = map { $_->{struct} => 1 } grep { ($_->{define} // '') eq 'yes' } map { Statement::spec($_) } @statements;
my @own = grep { !/::/ && !$imported{$_}++ } map(Statement::spec($_)->{struct}, @statements);
print "use super::{", join(', ', @own), "};\n" if @own;
my $definitions = definitions(@statements);
print "\n" if @own && $definitions;
print $definitions;
for my $path (@schedule_specs) {
    print "\n/// The schedules of each filing (crate::schedule), oldest first: a\n/// static, in the binary's read-only data, filed once and so never built.\n";
    print "pub fn schedules() -> &'static [crate::schedule::Schedule] {\n    static ALL: &[crate::schedule::Schedule] = &[\n";
    for my $b (Statement::schedules($path)) {
        for my $f (@filings) {
            # "until DAY": the block's filings end there (where a typed
            # struct reads the rest: a schedule isn't kept twice).
            next if defined $b->{until} && $f->{day} gt $b->{until};
            my ($rows, $scale) = Statement::rows($b, $f->{path});
            next unless $rows;
            my $months = $b->{period} eq 'quarter' && $f->{form} eq '10-Q' ? 3 : $f->{months};
            my $period = $b->{period} eq 'pit' ? undef : $period{$months};
            my $literal = Statement::schedule_literal($b, $rows, $scale, $f->{day}, $period, '        ') or next;
            print $literal, ",\n";
        }
    }
    print "    ];\n    ALL\n}\n";
}
for my $path (@statements) {
    my $spec = Statement::spec($path);
    my $flow = $spec->{flow} // '';
    print "\n/// Each filing's $spec->{struct}, oldest first: a static, in the binary's\n/// read-only data.\n";
    print "pub fn $spec->{fn}() -> &'static [$spec->{struct}] {\n    static ALL: &[$spec->{struct}] = &[\n";
    if (($spec->{form} // '') eq '8-K') {
        # Each quarter's first exhibit that has the table: a quarter's
        # results come in several (a deliveries release, then the update
        # letter), not each with it.
        for my $day (grep { $_ ge $since } sort keys %results) {
            my ($rows, $scale);
            for my $path (@{$results{$day}}) { ($rows, $scale) = Statement::rows($spec, $path); last if $rows }
            unless ($rows) { warn "$day 8-K: no $spec->{struct}\n"; next }
            my $period = $spec->{period} ? 'ThreeMonths' : undef;
            print Statement::literal($spec, $rows, $scale, 0, $day, $period, '        '), ",\n";
        }
        print "    ];\n    ALL\n}\n";
        next;
    }
    for my $f (@filings) {
        my ($rows, $scale) = Statement::rows($spec, $f->{path});
        unless ($rows) { warn "$f->{day} $f->{form}: no $spec->{struct}\n"; next }
        my $months = $flow eq 'quarter' && $f->{form} eq '10-Q' ? 3 : $f->{months};
        my $period = $spec->{period} ? $period{$months} : undef;
        print Statement::literal($spec, $rows, $scale, 0, $f->{day}, $period, '        '), ",\n";
    }
    print "    ];\n    ALL\n}\n";
}

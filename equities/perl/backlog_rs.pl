#!/usr/bin/perl
# backlog_rs.pl CACHE TICKER=CIK...: each company's remaining performance
# obligations (us-gaap RevenueRemainingPerformanceObligation: revenue
# contracted and not yet recognized, the backlog), as its 10-Qs and 10-Ks
# filed them; for each period end the latest filing's figure (a later
# filing may restate it). From two places in CACHE/CIK:
#
#   the company-concept file fetch_concept.pl brings (the whole-company
#   facts, every filing's), and
#   each cached filing's own inline XBRL: the whole where the concept file
#   lacks it (Amazon tags its total on a timing axis, which the API leaves
#   out), and every customer it names on srt:MajorCustomersAxis (Amazon's
#   OpenAI).
#
# As Rust for src/sources/backlog_filed.rs, on standard output; a line a
# company to standard error.
use strict;
use warnings;
use JSON::PP;

my ($cache, @companies) = @ARGV;
die "usage: backlog_rs.pl CACHE TICKER=CIK...\n" unless @companies;

# A filing's form and day, by accession (no dashes), from submissions.json.
sub filings {
    my ($dir) = @_;
    my %by;
    for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
        open my $h, '<', $json or next;
        my $j = eval { decode_json(do { local $/; <$h> }) } or next;
        my $r = $j->{filings}{recent} // $j;
        for my $i (0 .. $#{$r->{form} // []}) {
            (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
            $by{$acc} = { form => $r->{form}[$i], filed => $r->{filingDate}[$i] };
        }
    }
    return \%by;
}

# "amzn:OpenAIGroupPBCMember" as "OpenAI Group PBC".
sub member_name {
    my ($m) = @_;
    $m =~ s/^[a-z-]+://;
    $m =~ s/Member$//;
    $m =~ s/([a-z0-9])([A-Z])/$1 $2/g;
    $m =~ s/([A-Z]+)([A-Z][a-z])/$1 $2/g;
    return $m;
}

# A filing's backlog facts from its inline XBRL: [end, customer or '', usd].
sub ixbrl {
    my ($doc) = @_;
    open my $h, '<', $doc or return;
    my $html = do { local $/; <$h> };
    close $h;
    my %context;
    while ($html =~ m{<xbrli:context id="([^"]+)">(.*?)</xbrli:context>}sg) {
        my ($id, $c) = ($1, $2);
        my ($instant) = $c =~ m{<xbrli:instant>(\d{4}-\d{2}-\d{2})</xbrli:instant>} or next;
        my @explicit = $c =~ m{<xbrldi:explicitMember dimension="([^"]+)">([^<]+)</xbrldi:explicitMember>}g;
        $context{$id} = { instant => $instant, explicit => [@explicit] };
    }
    my @facts;
    while ($html =~ m{<ix:nonFraction([^>]*name="us-gaap:RevenueRemainingPerformanceObligation"[^>]*)>(.*?)</ix:nonFraction>}sg) {
        my ($attrs, $inner) = ($1, $2);
        my ($ctx) = $attrs =~ /contextRef="([^"]+)"/ or next;
        my $c = $context{$ctx} or next;
        my ($scale) = $attrs =~ /scale="(-?\d+)"/;
        (my $v = $inner) =~ s/<[^>]+>//g;
        $v =~ s/[,\s]//g;
        next unless $v =~ /^\d+(\.\d+)?$/;
        $v *= 10 ** ($scale // 0);
        $v = -$v if $attrs =~ /sign="-"/;
        my %dims = @{$c->{explicit}};
        my $customer = '';
        if (keys %dims) {
            # Only the whole, or a customer's share of it.
            next unless keys %dims == 1 && $dims{'srt:MajorCustomersAxis'};
            $customer = member_name($dims{'srt:MajorCustomersAxis'});
        }
        push @facts, [$c->{instant}, $customer, $v];
    }
    return @facts;
}

my (@totals, @customers);
for my $c (@companies) {
    my ($ticker, $cik) = split /=/, $c;
    my $dir = "$cache/$cik";
    my $filings = filings($dir);
    my (%total, %customer);
    # The concept file's whole-company facts.
    if (open my $f, '<', "$dir/concept-RevenueRemainingPerformanceObligation.json") {
        my $j = decode_json(do { local $/; <$f> });
        for my $fact (@{$j->{units}{USD} // []}) {
            next unless $fact->{form} =~ /^10-[KQ]/;
            my $kept = $total{$fact->{end}};
            $total{$fact->{end}} = { usd => $fact->{val}, form => $fact->{form}, filed => $fact->{filed} } if !$kept || $fact->{filed} gt $kept->{filed};
        }
    }
    # Each filing's inline XBRL: the whole where the concept file has none
    # for that end, and the customers.
    for my $acc_dir (glob "$dir/*") {
        my ($acc) = $acc_dir =~ m{(\d{18})$} or next;
        my $filing = $filings->{$acc} or next;
        next unless $filing->{form} =~ /^10-[KQ]/;
        for my $doc (grep { m{/[a-z]+-\d{8}\.htm$} } glob "$acc_dir/*.htm") {
            for my $fact (ixbrl($doc)) {
                my ($end, $who, $usd) = @$fact;
                my $row = { usd => $usd, form => $filing->{form}, filed => $filing->{filed} };
                if ($who eq '') {
                    my $kept = $total{$end};
                    $total{$end} = $row if !$kept || ($kept->{from_ixbrl} && $row->{filed} gt $kept->{filed});
                    $total{$end}{from_ixbrl} //= 1 unless $kept;
                } else {
                    my $kept = $customer{"$end\t$who"};
                    $customer{"$end\t$who"} = $row if !$kept || $row->{filed} gt $kept->{filed};
                }
            }
        }
    }
    my @ends = sort keys %total;
    push @totals, map { [$ticker, $_, $total{$_}] } @ends;
    push @customers, map { my ($end, $who) = split /\t/; [$ticker, $end, $who, $customer{$_}] } sort keys %customer;
    printf STDERR "%s: %d period ends, %s to %s; %d customer figures\n", $ticker, scalar @ends, $ends[0] // '-', $ends[-1] // '-', scalar keys %customer;
}

sub date { my ($y, $m, $d) = split /-/, $_[0]; sprintf 'chrono::NaiveDate::from_ymd_opt(%d, %d, %d).unwrap()', $y, $m, $d }
sub esc { (my $s = $_[0]) =~ s/["\\]//g; $s }

print "//! Each company's remaining performance obligations (the backlog), as\n"
    . "//! its 10-Qs and 10-Ks filed them: EDGAR's company-concept API\n"
    . "//! (perl/fetch_concept.pl) and the filings' own inline XBRL, the latest\n"
    . "//! filing's figure for each period end; and each customer a filer names\n"
    . "//! in it. Generated: regenerate rather than edit (perl/backlog_rs.pl).\n\n"
    . "use super::backlog::{Backlog, CustomerBacklog};\n\n"
    . "/// The whole, oldest first within each company.\n"
    . "pub static FILED: &[Backlog] = &[\n";
printf "    Backlog { ticker: \"%s\", end: %s, usd: %.1f, form: \"%s\", filed: %s },\n", $_->[0], date($_->[1]), $_->[2]{usd}, $_->[2]{form}, date($_->[2]{filed}) for @totals;
print "];\n\n/// A named customer's share, oldest first within each company.\n"
    . "pub static CUSTOMERS: &[CustomerBacklog] = &[\n";
printf "    CustomerBacklog { ticker: \"%s\", end: %s, customer: \"%s\", usd: %.1f, form: \"%s\", filed: %s },\n", $_->[0], date($_->[1]), esc($_->[2]), $_->[3]{usd}, $_->[3]{form}, date($_->[3]{filed}) for @customers;
print "];\n";

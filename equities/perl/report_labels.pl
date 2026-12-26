#!/usr/bin/perl
# report_labels.pl CACHE/CIK REPORT-REGEX: one statement's line labels over
# a company's filings, with how many print each and when (ReportLabels.pm);
# glued's "labels" answers the same from its resident process.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use ReportLabels;

my ($dir, $want) = @ARGV;
die "usage: report_labels.pl CACHE/CIK REPORT-REGEX\n" unless defined $want;
my ($filings, @rows) = ReportLabels::labels($dir, $want);
print "$filings filings\n";
printf "%3d  %-10s  %-10s  %s\n", @$_ for @rows;

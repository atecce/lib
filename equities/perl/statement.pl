#!/usr/bin/perl
# statement.pl SPEC FILE.htm DATE [DATE ...]: a statement from a filing's
# HTML, as the Rust struct literal its spec names, one per DATE (each date
# a column of the statement, in the filing's order: the period filed, then
# the comparison). The spec's format is Statement.pm's.
use strict; use warnings;
use FindBin;
use lib $FindBin::Bin;
use Statement;

my ($spec_path, $file, @dates) = @ARGV;
die "usage: statement.pl SPEC FILE.htm DATE [DATE ...]\n" unless @dates;
my $spec = Statement::spec($spec_path);
my ($statement, $scale) = Statement::rows($spec, $file);
die "$file: no statement from /$spec->{from}/ to /$spec->{to}/\n" unless $statement;
print Statement::literal($spec, $statement, $scale, $_, $dates[$_], undef), ",\n" for 0 .. $#dates;

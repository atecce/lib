#!/usr/bin/perl
# mentions_rs.pl COMPANY_TICKERS.json: the news's company registry as Rust
# (Mentions.pm's aliases, tickers and words), for equities/src/mentions_table.rs.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Mentions;

my ($path) = @ARGV;
die "usage: mentions_rs.pl COMPANY_TICKERS.json\n" unless defined $path;
print Mentions::rust($path);

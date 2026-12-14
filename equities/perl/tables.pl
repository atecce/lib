#!/usr/bin/perl
# tables.pl FILE.htm: a filing's HTML tables as text (Tables.pm): a row a
# line, its cells split by tabs, a blank line after each table. The ground
# the statement specs read.
use strict; use warnings;
use FindBin;
use lib $FindBin::Bin;
use Tables;
local $/;
my $html = <>;
print Tables::text($html);

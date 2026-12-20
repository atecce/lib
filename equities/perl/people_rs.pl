#!/usr/bin/perl
# people_rs.pl [--fetch CONTACT] CACHE/CIK: a company's people from its
# insiders' Form 4s as Rust (People.pm), for companies/<ticker>/people.rs;
# --fetch first fills the cache with the Form 4s it lacks from EDGAR (with
# CONTACT as the SEC's User-Agent).
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use People;

my $contact;
$contact = (shift, shift)[1] if @ARGV && $ARGV[0] eq '--fetch';
my ($dir) = @ARGV;
die "usage: people_rs.pl [--fetch CONTACT] CACHE/CIK\n" unless defined $dir && -d $dir;
my ($cik) = $dir =~ m{(\d+)/?$} or die "$dir: no CIK at its end\n";
warn "fetched ", People::fetch($dir, $cik, $contact), " Form 4s\n" if defined $contact;
print People::rust($dir, $cik, $contact);

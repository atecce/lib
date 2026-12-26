#!/usr/bin/perl
# results_8ks.pl SUBMISSIONS.json...: each 8-K reporting results (item
# 2.02), as "filed accession primary-document", oldest first. ITEMS (a
# regex of item numbers) picks others: "1\.01|7\.01|8\.01" for the
# agreements and announcements a company makes (perl/agreements_rs.pl);
# SINCE (YYYY-MM-DD) leaves out the 8-Ks filed before it. FORMS=6-K reads a
# foreign issuer's 6-Ks instead (they carry no item numbers: all of them).
use strict;
use warnings;
use JSON::PP;

my $items = $ENV{ITEMS} // '2\.02';
my $since = $ENV{SINCE} // '';
my $forms = $ENV{FORMS} // '8-K';
my @out;
for my $file (@ARGV) {
    open my $in, '<', $file or die "$file: $!";
    my $j = decode_json(do { local $/; <$in> });
    close $in;
    my $f = $j->{filings} ? $j->{filings}{recent} : $j;
    for my $i (0 .. $#{ $f->{form} }) {
        next unless $f->{form}[$i] eq $forms && ($forms ne '8-K' || ($f->{items}[$i] // '') =~ /$items/) && $f->{filingDate}[$i] ge $since;
        push @out, join ' ', $f->{filingDate}[$i], $f->{accessionNumber}[$i], $f->{primaryDocument}[$i];
    }
}
print "$_\n" for sort @out;

#!/usr/bin/perl
# results_8ks.pl SUBMISSIONS.json...: each 8-K reporting results (item
# 2.02), as "filed accession primary-document", oldest first.
use strict;
use warnings;
use JSON::PP;

my @out;
for my $file (@ARGV) {
    open my $in, '<', $file or die "$file: $!";
    my $j = decode_json(do { local $/; <$in> });
    close $in;
    my $f = $j->{filings} ? $j->{filings}{recent} : $j;
    for my $i (0 .. $#{ $f->{form} }) {
        next unless $f->{form}[$i] eq '8-K' && ($f->{items}[$i] // '') =~ /2\.02/;
        push @out, join ' ', $f->{filingDate}[$i], $f->{accessionNumber}[$i], $f->{primaryDocument}[$i];
    }
}
print "$_\n" for sort @out;

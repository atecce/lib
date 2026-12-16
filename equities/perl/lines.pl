#!/usr/bin/perl
# lines.pl SPEC FILE.htm: the statement the spec finds in one filing, a row
# a line: its label, its first figure, and the fields whose terms match
# its label (positions, @n, aside), or "UNREAD": where a statement's lines
# don't come to its totals, what's missing or read twice.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Statement;

my ($path, $file) = @ARGV;
die "usage: lines.pl SPEC FILE.htm\n" unless defined $file;
my $spec = Statement::spec($path);
my ($rows) = Statement::rows($spec, $file);
die "$file: no statement\n" unless $rows;
for my $r (@$rows) {
    my ($label, $figure) = ($r->[0], $r->[1] // '');
    next if $figure eq '';
    my @fields;
    for my $f (@{ $spec->{fields} }) {
        my ($name, $alternatives) = @$f;
        for my $term (map { @$_ } @$alternatives) {
            my ($expr) = $term =~ /^(.*?)(?:\s+if\s+.*)?$/;
            (my $re = $expr) =~ s{@-?\d+(?:/\d+)?$}{};
            if ($label =~ /$re/) { push @fields, $name; last }
        }
    }
    printf "%-70.70s %14s  %s\n", $label, $figure, @fields ? join(', ', @fields) : 'UNREAD';
}

#!/usr/bin/perl
# datafiles-check.pl [FILE...]: lib's hand-kept data files held to what
# each declares of itself, so tracks editing them in parallel insert by
# position and a rebase can't leave a file half-shaped. A file opts in by
# a line in its head:
#
#   #! columns=N key=C[,C...] [sorted]
#
# N tab-separated fields on every row; the key (1-based columns, joined)
# once; with "sorted", rows in the key's byte order (LC_ALL=C sort's).
# Comments and blank lines only before the first row; a trailing newline.
# Without FILEs, every src/*.txt and src/*.tsv that declares one. Prints
# each problem as FILE:LINE: what, exits 1 if any (a Rust test runs it).
use strict;
use warnings;
use File::Basename qw(dirname);

sub declares { my ($f) = @_; open my $fh, '<', $f or return 0; while (my $l = <$fh>) { return 1 if $l =~ /^#! /; last unless $l =~ /^#|^\s*$/ } return 0 }
my @files = @ARGV ? @ARGV : sort(grep { declares($_) } glob(dirname(__FILE__) . '/../src/*.{txt,tsv}'));
my $bad = 0;
sub problem { my ($f, $n, $what) = @_; (my $short = $f) =~ s{.*/src/}{src/}; print "$short:$n: $what\n"; $bad = 1 }

for my $file (@files) {
    open my $fh, '<:raw', $file or do { problem($file, 0, "can't read: $!"); next };
    local $/; my $text = <$fh>; close $fh;
    problem($file, 0, 'no trailing newline') if length $text && substr($text, -1) ne "\n";
    my ($columns, @key, $sorted);
    my ($rows, $prev, %seen) = (0, undef);
    my $n = 0;
    for my $line (split /\n/, $text) {
        $n++;
        if ($line =~ /^#! (.*)$/) {
            my $d = $1;
            ($columns) = $d =~ /\bcolumns=(\d+)/;
            my ($k) = $d =~ /\bkey=([\d,]+)/;
            @key = map { $_ - 1 } split /,/, ($k // '1');
            $sorted = $d =~ /\bsorted\b/;
            problem($file, $n, 'a directive needs columns=N') unless $columns;
            next;
        }
        if ($line =~ /^#/ || $line =~ /^\s*$/) {
            problem($file, $n, 'a comment or blank line among the rows') if $rows;
            next;
        }
        $rows++;
        defined $columns or do { problem($file, $n, 'a row before the #! directive'); last };
        my @f = split /\t/, $line, -1;
        problem($file, $n, scalar(@f) . " fields, not $columns") if @f != $columns;
        my $key = join "\t", map { $f[$_] // '' } @key;
        problem($file, $n, "key \"" . ($key =~ s/\t/ · /gr) . "\" again (line $seen{$key})") if $seen{$key};
        $seen{$key} //= $n;
        problem($file, $n, "out of order: \"" . ($key =~ s/\t/ · /gr) . "\" after \"" . ($prev =~ s/\t/ · /gr) . "\"") if $sorted && defined $prev && ($prev cmp $key) > 0;
        $prev = $key;
    }
}
exit $bad;

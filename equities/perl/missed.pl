#!/usr/bin/perl
# missed.pl [--since DAY] CIK-DIRECTORY SCHEDULES-SPEC NAME: for each filing
# whose schedule NAME isn't read, the tables that have a row its "to"
# matches, by their first labels: what its "from" or "has" should say.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use JSON::PP;
use Statement;

my $since = '';
if (@ARGV && $ARGV[0] eq '--since') { shift; $since = shift }
my ($dir, $path, $name) = @ARGV;
die "usage: missed.pl [--since DAY] CIK-DIRECTORY SCHEDULES-SPEC NAME\n" unless defined $name;
my ($block) = grep { $_->{name} eq $name } Statement::schedules($path) or die "no schedule $name\n";

my %file_of;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{ $r->{form} // [] }) {
        next unless $r->{form}[$i] =~ /^10-[KQ]$/;
        my $day = $r->{reportDate}[$i] or next;
        next if $day lt $since;
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        my $file = "$dir/$acc/$r->{primaryDocument}[$i]";
        $file_of{$day} = $file if -f $file;
    }
}
for my $day (sort keys %file_of) {
    my ($rows) = Statement::rows($block, $file_of{$day});
    next if $rows;
    my @candidates;
    for my $table (split /\n\n/, `"$FindBin::Bin/tables.pl" "$file_of{$day}"`) {
        my @labels = map { (split /\t/, $_)[0] // '' } split /\n/, $table;
        next unless grep { $_ =~ /$block->{to}/ } @labels;
        my @first = grep { length } @labels[0 .. ($#labels < 3 ? $#labels : 3)];
        push @candidates, join(' | ', @first);
    }
    printf "%s: %s\n", $day, @candidates ? join(' || ', @candidates[0 .. ($#candidates < 1 ? $#candidates : 1)]) : 'no table has its last row';
}

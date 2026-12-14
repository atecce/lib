#!/usr/bin/perl
# unmapped.pl CIK-DIRECTORY SPEC: the rows with a figure in each filing's
# statement that no field of the spec reads (totals and subtotals left
# out), by label, with the filings that have them: what a struct lacks.
use strict; use warnings;
use FindBin;
use lib $FindBin::Bin;
use JSON::PP;
use Statement;

my ($dir, $path) = @ARGV;
my $spec = Statement::spec($path);
my @res = map { map { my $t = $_; $t =~ s/@-?\d+$//; $t } map { @$_ } @{$_->[1]} } @{$spec->{fields}};
my %seen;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{$r->{form} // []}) {
        next unless $r->{form}[$i] =~ /^10-[KQ]$/;
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        my $file = "$dir/$acc/$r->{primaryDocument}[$i]";
        next unless -f $file;
        my ($rows) = Statement::rows($spec, $file) or next;
        for my $row (@$rows) {
            my ($label, $fig) = @$row;
            next unless defined $fig && $fig =~ /\d/;
            next if $label =~ /^(Total|Gross|Income|Operating income|Net cash|Cash (generated|used|provided)|Net (income|loss|increase|decrease|change))/i;
            next if grep { $label =~ /$_/ } @res;
            push @{$seen{$label}}, $r->{reportDate}[$i];
        }
    }
}
for my $label (sort { @{$seen{$b}} <=> @{$seen{$a}} } keys %seen) {
    my @d = sort @{$seen{$label}};
    printf "%3d  %-70s %s..%s\n", scalar @d, substr($label, 0, 70), $d[0], $d[-1];
}

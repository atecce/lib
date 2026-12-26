#!/usr/bin/perl
# schedule_labels.pl GENERATED.rs [NAME-REGEX]: each schedule's lines over
# the years, from a company's generated schedules (segments.rs, filed.rs):
# per schedule name, each line's label (footnote marks dropped), how many
# filings print it, and the first and last day: what a typed struct of
# the schedule needs as fields, which of them Options.
use strict;
use warnings;

my ($path, $only) = @ARGV;
die "usage: schedule_labels.pl GENERATED.rs [NAME-REGEX]\n" unless $path;
open my $h, '<', $path or die "$path: $!\n";
my $text = do { local $/; <$h> };
close $h;

my (%seen, %order);
my $n = 0;
while ($text =~ /crate::schedule::Schedule \{\s*name: "([^"]+)",\s*date: chrono::NaiveDate::from_ymd_opt\((\d+), (\d+), (\d+)\)\.unwrap\(\),.*?lines: &\[(.*?)\],\s*\}/sg) {
    my ($name, $day, $lines) = ($1, sprintf('%04d-%02d-%02d', $2, $3, $4), $5);
    next if defined $only && $name !~ /$only/;
    while ($lines =~ /\("((?:[^"\\]|\\.)*)",/g) {
        my $label = $1;
        $label =~ s/\s+\([a-z0-9]{1,2}\)$//;
        my $s = $seen{$name}{$label} //= { count => 0, first => $day, last => $day };
        $order{$name}{$label} //= $n++;
        $s->{count}++;
        $s->{first} = $day if $day lt $s->{first};
        $s->{last} = $day if $day gt $s->{last};
    }
}
for my $name (sort keys %seen) {
    print "== $name\n";
    for my $label (sort { $order{$name}{$a} <=> $order{$name}{$b} } keys %{ $seen{$name} }) {
        my $s = $seen{$name}{$label};
        printf "%4d  %s  %s  %s\n", $s->{count}, $s->{first}, $s->{last}, $label;
    }
}

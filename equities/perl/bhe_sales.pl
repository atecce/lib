#!/usr/bin/perl
# bhe_sales.pl CACHE/1081316 [UTILITY]: Berkshire Hathaway Energy's
# utilities' electricity sales by class (GWh), each year, from its combined
# 10-Ks' discussion of results ("Sales (GWhs): Residential 18,270 18,253
# ..."), as CSV: utility,year,class,GWh. Each table is the utility's named
# nearest before it (PacifiCorp, MidAmerican Energy, Nevada Power, Sierra
# Pacific); of a 10-K's columns, the first two are its year's and the prior
# year's; a year shown twice is the later 10-K's. UTILITY limits to one.
use strict;
use warnings;

my ($dir, $only) = @ARGV;
die "usage: bhe_sales.pl CACHE/1081316 [UTILITY]\n" unless defined $dir && -d $dir;
# PacifiCorp's 10-Ks to 2019 join industrial, irrigation and other in one
# row: a class of its own, not comparable with the later rows apart.
my @classes = ('Residential', 'Commercial', 'Industrial', 'Industrial, irrigation and other', 'Other', 'Total fully bundled', 'Distribution only service',
               'Total retail', 'Wholesale', 'Total sales', 'Total GWhs sold');
my $names = qr/\b(PacifiCorp|MidAmerican Energy|Nevada Power|Sierra Pacific)\b/;
my (%v, %from);
for my $file (sort grep { !m{/R\d+\.htm$} } glob "$dir/*/bhe*.htm") {
    my ($acc) = $file =~ m{/(\d{18})/};
    open my $h, '<', $file or next;
    my $t = do { local $/; <$h> };
    $t =~ s/<[^>]+>/ /g; $t =~ s/&#160;|&nbsp;/ /g; $t =~ s/&amp;/&/g; $t =~ s/&#\d+;/ /g; $t =~ s/\s+/ /g;
    while ($t =~ /years ended December 31: (20\d\d) (20\d\d) Change/g) {
        my ($y1, $y0, $at) = ($1, $2, $+[0]);
        my $table = substr $t, $at, 1600;
        next unless $table =~ /^.{0,600}?Sales \(GWhs?\):/;
        my $before = substr $t, ($at > 6000 ? $at - 6000 : 0), ($at > 6000 ? 6000 : $at);
        my @n = $before =~ /$names/g or next;
        my $utility = $n[-1];
        next if $only && $utility ne $only;
        my ($sales) = $table =~ /Sales \(GWhs?\):(.*?)(?:Average number|$)/ or next;
        for my $c (@classes) {
            my ($a, $b) = $sales =~ /\Q$c\E(?: \(\d\))? \(?([\d,]+)\)? \(?([\d,]+)\)?/ or next;
            s/,//g for $a, $b;
            for ([$y1, $a], [$y0, $b]) {
                my ($y, $x) = @$_;
                my $k = "$utility,$y,$c";
                next if $from{$k} && $from{$k} gt $acc;
                ($v{$k}, $from{$k}) = ($x, $acc);
            }
        }
    }
}
die "no sales tables read\n" unless %v;
print "utility,year,class,GWh\n";
# The class quoted where it holds a comma ("Industrial, irrigation and other").
for (sort keys %v) {
    my ($u, $y, $c) = split /,/, $_, 3;
    $c = qq("$c") if $c =~ /,/;
    print "$u,$y,$c,$v{$_}\n";
}

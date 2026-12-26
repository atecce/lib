#!/usr/bin/perl
# epa_vehicles.pl [DOCUMENT#SHEET=]YY.tsv...: the EPA's certification test cars (its "Data on
# Cars used for Testing Fuel Economy", a model year a workbook, through
# xlsx_tsv.pl) as one row a make, model and powertrain, for
# src/vehicles.tsv (equities::vehicles):
#
#   powertrain   electric (tested on electricity alone), plug-in (on
#                electricity and fuel), gasoline, diesel, hydrogen, e85
#   tests        the test vehicles behind the row
#   hp, lbs      rated horsepower, equivalent test weight (medians)
#   a, b, c      the target road-load coefficients (lbf, lbf/mph,
#                lbf/mph²; medians): the force to move it at v mph is
#                a + b·v + c·v², rolling resistance and drag together
#   mpg          fuel's combined, unadjusted: 55% city (FTP), 45% highway
#                (HWY), the harmonic mean, median over test vehicles; not
#                the window sticker's (lower), and none for electric
#   co2          grams a mile, combined likewise
#   drive        the commonest drive system
#   document     the workbook it was read from (src/documents.tsv's id,
#                as the argument names it: epa-testcar-26#1=26.tsv is
#                sheet 1 of epa-testcar-26, through xlsx_tsv.pl)
#   sheet        that workbook's sheet
#
# Wheel options ("(18'' Wheels)") are one model. A row is what the EPA
# tested; what sold is the makers' own figures.
use strict;
use warnings;
use utf8;
binmode STDOUT, ':utf8';

sub median { my @v = sort { $a <=> $b } grep { defined && $_ ne '' } @_; return undef unless @v; return @v % 2 ? $v[$#v / 2] : ($v[@v / 2 - 1] + $v[@v / 2]) / 2 }

my (%veh, %fuels);   # test vehicle id => what's known; model key => fuels tested
for my $arg (@ARGV) {
    my ($document, $sheet, $file) = $arg =~ /^([^#=]+)#(\d+)=(.+)$/ ? ($1, $2, $3) : ('', '', $arg);
    open my $fh, '<:utf8', $file or die "$file: $!";
    my $head = <$fh>; chomp $head;
    my %col; my @h = split /\t/, $head; @col{@h} = 0 .. $#h;
    my $g = sub { my ($r, $n) = @_; defined $col{$n} or die "no column $n in $file\n"; return $r->[$col{$n}] // '' };
    while (my $line = <$fh>) {
        chomp $line;
        my @r = split /\t/, $line, -1;
        my ($year, $make, $model) = ($g->(\@r, 'Model Year'), $g->(\@r, 'Represented Test Veh Make'), $g->(\@r, 'Represented Test Veh Model'));
        next unless $year =~ /^\d{4}$/ && $make ne '' && $model ne '';
        next if $g->(\@r, 'Police - Emergency Vehicle?') =~ /^Y/i;
        $model =~ s/\s*\((?:[^()]*Wheels?[^()]*)\)//gi;
        $model =~ s{\s*w/\s*\d+\s*(?:"|''|-?inch|in\.?)?\s*wheels?}{}gi;
        $model =~ s/\s+/ /g; $model =~ s/^\s+|\s+$//g;
        # A make as the EPA spells it, one way: Lucid's is filed as a year.
        $make = $g->(\@r, 'Vehicle Manufacturer Name') if $make =~ /^\d{4}$/;
        $make =~ s/,?\s+(USA|America|North America)?,?\s*(Inc|LLC|Ltd|SpA|AG|Automotive Ltd|Automobili)\.?$//i;
        $make =~ s/\s+USA$//i;
        my %as = (KIA => 'Kia', BENTLEY => 'Bentley', 'Range Rover' => 'Land Rover', 'Rolls Royce' => 'Rolls-Royce', 'INEOS Automotive' => 'INEOS', 'Pagani' => 'Pagani');
        $make = $as{$make} // $as{uc $make} // $make;
        $make = join ' ', map { ucfirst lc } split / /, $make if $make eq uc $make && length $make > 3;
        my $fuel = $g->(\@r, 'Test Fuel Type Description');
        my $kind = $fuel =~ /Electric/i ? 'electricity' : $fuel =~ /Diesel/i ? 'diesel' : $fuel =~ /Hydrogen/i ? 'hydrogen' : $fuel =~ /E85/i ? 'e85' : 'gasoline';
        my $key = join "\t", $year, $make, $model;
        $fuels{$key}{$kind}++;
        # Fuel tested charge-depleting: a plug-in hybrid's battery run down.
        $fuels{$key}{plugin}++ if $kind ne 'electricity' && $g->(\@r, 'Test Category') eq 'CD';
        my $id = $g->(\@r, 'Test Vehicle ID') . "\t" . $key;
        my $v = $veh{$id} //= { key => $key };
        $v->{from}{"$document\t$sheet"} = 1;
        $v->{hp} //= $g->(\@r, 'Rated Horsepower');
        $v->{lbs} //= $g->(\@r, 'Equivalent Test Weight (lbs.)');
        for (['a', 'Target Coef A (lbf)'], ['b', 'Target Coef B (lbf/mph)'], ['c', 'Target Coef C (lbf/mph**2)']) { $v->{$_->[0]} //= $g->(\@r, $_->[1]) }
        $v->{drive} //= $g->(\@r, 'Drive System Description');
        my ($cat, $fe, $co2) = ($g->(\@r, 'Test Category'), $g->(\@r, 'RND_ADJ_FE'), $g->(\@r, 'CO2 (g/mi)'));
        next unless $kind ne 'electricity' && $cat =~ /^(FTP|HWY)$/ && $fuel !~ /Cold/i;
        $v->{"fe_$cat"} //= $fe if $fe =~ /^[\d.]+$/ && $fe > 0 && $fe < 200;   # 9999.99: none
        $v->{"co2_$cat"} //= $co2 if $co2 =~ /^[\d.]+$/ && $co2 > 0;
        $v->{fuel} //= $kind;
    }
}

my %rows;
for my $v (values %veh) {
    my $f = $fuels{$v->{key}};
    my $pt = $f->{plugin} ? 'plug-in' : $f->{electricity} ? (grep { $_ ne 'electricity' } keys %$f) ? 'plug-in' : 'electric'
           : $f->{hydrogen} ? 'hydrogen' : $f->{diesel} ? 'diesel' : $f->{gasoline} ? 'gasoline' : 'e85';
    push @{ $rows{"$v->{key}\t$pt"} }, $v;
}

print join("\t", qw(year make model powertrain tests hp lbs a b c mpg co2 drive document sheet)), "\n";
for my $k (sort keys %rows) {
    my @v = @{ $rows{$k} };
    my @mpg = map { ($_->{fe_FTP} && $_->{fe_HWY}) ? 1 / (0.55 / $_->{fe_FTP} + 0.45 / $_->{fe_HWY}) : undef } @v;
    my @co2 = map { ($_->{co2_FTP} && $_->{co2_HWY}) ? 0.55 * $_->{co2_FTP} + 0.45 * $_->{co2_HWY} : undef } @v;
    my %d; $d{$_->{drive}}++ for grep { $_->{drive} } @v;
    my ($drive) = sort { $d{$b} <=> $d{$a} || $a cmp $b } keys %d;
    my $n = sub { my ($x, $p) = @_; defined $x ? sprintf("%.${p}f", $x) : '' };
    # Where its test vehicles were read: one workbook and sheet, as a model
    # year is one workbook (space-separated if ever more).
    my %from; $from{$_} = 1 for map { keys %{ $_->{from} } } @v;
    my @from = sort keys %from;
    my $documents = join ' ', map { (split /\t/)[0] } @from;
    my $sheets = join ' ', map { (split /\t/)[1] } @from;
    print join("\t", $k, scalar @v, $n->(median(map { $_->{hp} } @v), 0), $n->(median(map { $_->{lbs} } @v), 0),
               $n->(median(map { $_->{a} } @v), 2), $n->(median(map { $_->{b} } @v), 4), $n->(median(map { $_->{c} } @v), 5),
               $n->(median(@mpg), 1), $n->(median(@co2), 0), $drive // '', $documents, $sheets), "\n";
}

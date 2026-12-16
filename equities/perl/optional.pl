#!/usr/bin/perl
# optional.pl COMPANY-DIR STRUCT.FIELD...: makes each field of a company's
# typed statement an Option, in place: in the spec of that struct
# (field?), the struct (f64 to Option<f64>), its impl_reported! (field to
# option), its impl blocks' sums (self.FIELD to self.FIELD.unwrap_or(0.0))
# and the module's hand-written literals of it (0.0 None, others Some).
# For a field some filings don't have (literals.pl warns "absent:
# STRUCT.FIELD"): written None there, not a 0 that can't be told from one
# filed. What it can't rewrite, the compiler says.
use strict;
use warnings;

my ($dir, @targets) = @ARGV;
die "usage: optional.pl COMPANY-DIR STRUCT.FIELD...\n" unless @targets;

sub slurp { my ($p) = @_; open my $h, '<', $p or die "$p: $!\n"; local $/; my $t = <$h>; close $h; $t }
sub spew { my ($p, $t) = @_; open my $h, '>', $p or die "$p: $!\n"; print $h $t; close $h }

# The module's top-level items, each "pub struct S {...}", "impl ... S
# {...}", "impl_reported! { S, ...}", "pub const X: S = S {...}" with the
# struct it's of: a top-level item runs to its closing line, "}" or "};".
sub items {
    my ($text) = @_;
    my @items;
    my @lines = split /(?<=\n)/, $text;
    my ($struct, $chunk) = (undef, '');
    for my $line (@lines) {
        if (!defined $struct) {
            if ($line =~ /^(?:pub struct (\w+)\b|impl\b.*?\b(\w+) \{\s*$|impl_reported! \{|pub const \w+: (\w+) = )/) {
                push @items, [undef, $chunk] if length $chunk;
                ($struct, $chunk) = ($1 // $2 // $3 // '?', $line);
                next;
            }
            $chunk .= $line;
            next;
        }
        $chunk .= $line;
        $struct = $1 if $struct eq '?' && $line =~ /^\s+(\w+),\s*$/;
        if ($line =~ /^\};?\s*$/) { push @items, [$struct, $chunk]; ($struct, $chunk) = (undef, '') }
    }
    push @items, [$struct, $chunk] if length $chunk;
    return @items;
}

my @items = items(slurp("$dir/mod.rs"));
my %spec_of;
for my $path (glob("$dir/*.spec")) {
    my $text = slurp($path);
    my ($struct) = $text =~ /^struct\s+(\S+)/m or next;
    $spec_of{$struct} = [$path, $text];
}
for my $target (@targets) {
    my ($struct, $field) = $target =~ /^(\w+)\.(\w+)$/ or die "STRUCT.FIELD: $target\n";
    my $spec = $spec_of{$struct} or die "$target: no spec of $struct\n";
    $spec->[1] =~ s/^\Q$field\E(\s)/$field?$1/m or die "$target: not in $spec->[0]\n";
    my $declared = 0;
    for my $item (grep { ($_->[0] // '') eq $struct } @items) {
        $declared += $item->[1] =~ s/^(\s*pub \Q$field\E: )f64,/${1}Option<f64>,/m ? 1 : 0;
        $item->[1] =~ s/(=>\s*)field(\s+\Q$field\E\b)/${1}option$2/g;
        $item->[1] =~ s/\bself\.\Q$field\E\b(?![.(\w])/self.$field.unwrap_or(0.0)/g;
        $item->[1] =~ s/^(\s+\Q$field\E: )(0\.0),$/${1}None,/mg;
        $item->[1] =~ s/^(\s+\Q$field\E: )(-?[\d_]+\.\d+),$/${1}Some($2),/mg;
    }
    die "$target: not a pub f64 field of $struct\n" unless $declared == 1;
}
spew("$dir/mod.rs", join '', map { $_->[1] } @items);
spew($_->[0], $_->[1]) for values %spec_of;
print scalar(@targets), " fields optional\n";

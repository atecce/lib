#!/usr/bin/perl
# onitems.pl [--except TICKER.FIELD]... STRUCT...: moves the specs of the
# structs named (IncomeStatement, CashFlowStatement), every company's, onto
# lib's items, in place:
#   - each field its struct's impl_reported! maps to an item ("Item =>
#     field f", "Item => option f") gives that item its regex terms: added
#     to the item's label list in src/item.rs ("Name => [r"...", ...]"),
#     each wording once;
#   - each such term in the spec becomes the item's name, its "@" kept, and
#     alternatives that come to name one item are it once.
# Terms with an "if", parts of a sum ("+": parts, not wordings of the
# item), and terms already naming an item, are left as they are; so is every term of a field named with --except (one whose item's
# label, now wider, reads another row in that company's statements).
# Then: cargo run -p equities --example items_pm > perl/Items.pm, and
# perl/regenerate.pl, which should print "as it was" for every file.
use strict;
use warnings;
use FindBin;

my %except;
while (@ARGV && $ARGV[0] eq '--except') { shift; my $f = shift // die "--except TICKER.FIELD\n"; $except{$f} = 1 }
my %structs = map { $_ => 1 } @ARGV;
die "usage: onitems.pl [--except TICKER.FIELD]... STRUCT...\n" unless %structs;

my $src = "$FindBin::Bin/../src";
sub slurp { my ($p) = @_; open my $h, '<', $p or die "$p: $!\n"; local $/; my $t = <$h>; close $h; $t }
sub spew { my ($p, $t) = @_; open my $h, '>', $p or die "$p: $!\n"; print $h $t; close $h }

# A struct's fields that impl_reported! maps to items: field => item.
sub mapped {
    my ($module, $struct) = @_;
    my ($block) = $module =~ /^impl_reported! \{\s*\Q$struct\E,\s*\[(.*?)^\s*\]/ms or return {};
    my %item_of;
    while ($block =~ /^\s*(\w+)\s*=>\s*(?:field|option)\s+(\w+),/mg) {
        my ($item, $field) = ($1, $2);
        $item_of{$field} = $item;
    }
    return \%item_of;
}

my (%labels, @order);     # item => [regex...], in the order first met
my $terms = 0;
for my $dir (sort glob("$src/companies/*")) {
    next unless -f "$dir/mod.rs";
    my ($ticker) = $dir =~ m{([^/]+)$};
    my $module = slurp("$dir/mod.rs");
    for my $path (sort glob("$dir/*.spec")) {
        my $spec = slurp($path);
        my ($struct) = $spec =~ /^struct\s+(\S+)/m or next;
        next unless $structs{$struct};
        my $item_of = mapped($module, $struct);
        my @lines = split /(?<=\n)/, $spec;
        for my $line (@lines) {
            my ($key, $gap, $rest, $tail) = $line =~ /^(\w+\??)(\s+)(\^.*?)(\s+!negative)?\n?$/ or next;
            (my $field = $key) =~ s/\?$//;
            my $item = $item_of->{$field} or next;
            next if $except{"$ticker.$field"};
            my @alternatives = map {
                my @parts = split /\s+\+\s+/;
                join ' + ', map {
                    my $term = $_;
                    # A part of a sum is a part, not a wording of the item.
                    if (@parts > 1 || $term =~ /\sif\s/ || $term !~ m{^(\^.*\$)((?:@-?\d+(?:/\d+)?)?)$}) { $term }
                    else {
                        my ($regex, $at) = ($1, $2);
                        die "$path: $field: a quote in $regex\n" if $regex =~ /"/;
                        push @order, $item unless $labels{$item};
                        push @{ $labels{$item} }, $regex unless grep { $_ eq $regex } @{ $labels{$item} || [] };
                        $terms++;
                        "$item$at";
                    }
                } @parts
            } split /\s+\|\|\s+/, $rest;
            # Alternatives now naming one item are that item once: its
            # label holds each of their wordings.
            my %once;
            @alternatives = grep { !$once{$_}++ } @alternatives;
            $line = $key . $gap . join(' || ', @alternatives) . ($tail // '') . "\n";
        }
        spew($path, join '', @lines);
    }
}

# Each item's label list: its own regexes, then the new.
my $path = "$src/item.rs";
my $text = slurp($path);
for my $item (@order) {
    $text =~ s{^(\s+)\Q$item\E(?: => \[(.*?)\])?( @ \[.*?\])?,$}{
        my ($indent, $had, $tags) = ($1, $2, $3);
        my @old = defined $had ? $had =~ /r"([^"]*)"/g : ();
        my @all = (@old, grep { my $r = $_; !grep { $_ eq $r } @old } @{ $labels{$item} });
        "$indent$item => [" . join(', ', map { qq{r"$_"} } @all) . "]" . ($tags // '') . ",";
    }me or die "$item: not a variant in $path\n";
}
spew($path, $text);
printf "%d terms onto %d items\n", $terms, scalar @order;

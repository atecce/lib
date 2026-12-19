package Registry;
# Every declared pattern the domain has, in one list: each item's label
# (Items.pm, generated from lib's equities::item), each named pattern
# (Patterns.pm), and each term of each company's specs (companies/<ticker>/
# *.spec: a field's alternatives and their summed rows, positions ("@n")
# and conditions ("if") set aside). What glued.pl answers "what already
# matches this label?" from, before a new pattern is written; where the
# patterns that settle are found to promote to an item, then to Rust.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Items;
use Patterns;

# all(COMPANIES-DIRECTORY): the entries, each { source, name, regex }:
# source "item", "pattern" or "spec"; a spec's name
# "ticker/spec.field" (its first row "ticker/spec.from", its last ".to",
# a row it must have ".has"). A spec term naming an item is recorded as
# the item, not again.
sub all {
    my ($companies) = @_;
    my @out;
    push @out, map { { source => 'item', name => $_, regex => $Items::LABEL{$_} } } sort keys %Items::LABEL;
    push @out, map { { source => 'pattern', name => $_, regex => $Patterns::PATTERN{$_} } } sort keys %Patterns::PATTERN;
    for my $path (sort glob("$companies/*/*.spec")) {
        my ($ticker, $spec) = $path =~ m{([^/]+)/([^/]+)\.spec$};
        open my $f, '<', $path or next;
        while (my $line = <$f>) {
            $line =~ s/(?:^|\s)#.*//; $line =~ s/\s+$//;
            my ($key, $rest) = $line =~ /^(\S+)\s+(.*)$/ or next;
            next if $key =~ /^(struct|fn|period|flow|scale|end|headings|columns|column|form|const|noheader)$/;
            (my $field = $key) =~ s/\?$//;
            $rest =~ s/\s+!negative$//;
            for my $alternative (split /\s+\|\|\s+/, $rest) {
                for my $term (split /\s+\+\s+/, $alternative) {
                    ($term) = split /\s+if\s+/, $term;
                    $term =~ s/@-?\d+(?:\/\d+)?$//;
                    next if $term =~ /^[A-Z][A-Za-z0-9]+$/;    # an item, recorded as one
                    push @out, { source => 'spec', name => "$ticker/$spec.$field", regex => $term };
                }
            }
        }
    }
    return @out;
}

# candidates(ENTRIES): the spec patterns written alike in two or more
# companies' specs (the same regex, an optional "Less: " or ".*$" tail
# aside): what has proven itself and isn't an item yet. Each
# [regex, [names...]], the most companies first.
sub candidates {
    my (@entries) = @_;
    my %by;
    for my $e (grep { $_->{source} eq 'spec' } @entries) {
        (my $key = $e->{regex}) =~ s/\.\*\$$/\$/;
        $key =~ s/^\^\(Less: \)\?/^/;
        push @{$by{$key}}, $e->{name};
    }
    my $companies = sub { my %t; $t{(split m{/}, $_)[0]} = 1 for @{$_[0]}; scalar keys %t };
    return map { [$_, $by{$_}] }
        sort { $companies->($by{$b}) <=> $companies->($by{$a}) || $a cmp $b }
        grep { $companies->($by{$_}) >= 2 } keys %by;
}

# matching(LABEL, ENTRIES): the entries whose regex matches LABEL.
sub matching {
    my ($label, @entries) = @_;
    return grep { my $re = $_->{regex}; eval { $label =~ /$re/ } } @entries;
}

1;

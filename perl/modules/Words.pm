package Words;
# The interpreter's own test module: a few named patterns, called by name
# from Rust (perl/src/lib.rs's tests). The modules that do real work are
# their crates' own (Mercury's crates/equities/perl).
use strict;
use warnings;

my %pattern = (
    # A figure as statements print it: digits with commas, negative in
    # parentheses.
    figure => qr/\(?\d[\d,]*\)?/,
    # A unit caption's word.
    unit => qr/(?<=in )(?:thousands|millions|billions)/,
    # An accession number's three parts, tab-separated in the answer.
    accession => qr/(\d{10})-(\d{2})-(\d{6})/,
);

# The first match of the named pattern in the text (its groups joined by
# tabs, if it has any), or undef.
sub first {
    my ($name, $text) = @_;
    my $p = $pattern{$name} or die "no pattern $name\n";
    my @m = $text =~ $p or return undef;
    return @m > 1 || defined $1 ? join("\t", @m) : $&;
}

# Every match, one a line.
sub all {
    my ($name, $text) = @_;
    my $p = $pattern{$name} or die "no pattern $name\n";
    my @found;
    push @found, $& while $text =~ /$p/g;
    return join "\n", @found;
}

1;

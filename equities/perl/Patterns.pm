package Patterns;
# Named regular expressions: what lib's Perl matches in filings' text,
# declared once, here, as data, and used by name (Patterns::pattern), not
# rewritten in each script; a pattern a Rust reader needs is ported from
# here. Through lib's perl crate, Rust calls them too (first, all).
use strict;
use warnings;

my $month = qr/January|February|March|April|May|June|July|August|September|October|November|December/;

our %PATTERN = (
    # A cell's figure as printed: "1,234", "(56)" (negative), "$ 17.01".
    figure          => qr/^\(?\$?\s*[\d,]+(?:\.\d+)?\)?$/,
    # A cell that says nothing: a dash ("—", "–", "-").
    dash            => qr/^[—–-]$/,
    # A percentage, as a management's discussion prints its tables.
    percent         => qr/^\(?-?[\d,]+(?:\.\d+)?\)?\s*%$/,
    # A long date, "September 30, 2026": month, day, year.
    long_date       => qr/\b($month)\s+(\d{1,2}),\s+(\d{4})\b/,
    # A column heading's period, "Nine Months Ended": its count of months.
    months_ended    => qr/\b(Three|Six|Nine|Twelve)\s+Months\s+Ended\b/i,
    # A statement's unit, "(in millions, except per share data)".
    unit            => qr/\(\s*(?:\$\s*)?in\s+(thousands|millions|billions)\b/i,
    # An EDGAR accession number, with or without its dashes: its parts.
    accession       => qr/^(\d{10})-?(\d{2})-?(\d{6})$/,
    # A footnote mark a label carries: "Total net revenue(a)", "Cash*".
    footnote        => qr/(?:\([a-z]\)|\*+)$/,
);

# The pattern NAME, or death.
sub pattern {
    my ($name) = @_;
    return $PATTERN{$name} // die "no pattern $name\n";
}

# The first match of the pattern NAME in TEXT: its captures, tab-separated,
# or the whole match when it has none; undef when it doesn't match.
sub first {
    my ($name, $text) = @_;
    return undef unless defined $text && $text =~ pattern($name);
    return $#- ? join("\t", map { $_ // '' } @{^CAPTURE}) : $&;
}

# Every match of the pattern NAME in TEXT, a line each (as first gives).
sub all {
    my ($name, $text) = @_;
    my $re = pattern($name);
    my @found;
    while (defined $text && $text =~ /$re/g) {
        push @found, $#- ? join("\t", map { $_ // '' } @{^CAPTURE}) : $&;
    }
    return join "\n", @found;
}

# The names of every pattern, a line each.
sub names {
    return join "\n", sort keys %PATTERN;
}

1;

#!/usr/bin/perl
# concentrations.pl CIK-DIRECTORY: where a holder's equity securities are
# concentrated, as each 10-Q and 10-K's investments note says in a
# sentence (Berkshire's: "approximately 69% of the aggregate fair value
# was concentrated in five companies (American Express Company – $21.0
# billion; Apple Inc. – $125.1 billion; ...)"), as Rust: a function
# returning each filing's, oldest first, for the company's module
# (companies/brk/filed_concentrations.rs, the struct its
# LargestHoldings). The first such sentence of a filing is its own
# period's (the comparison's follows). A filing without one is left out,
# and said so on standard error.
use strict;
use warnings;
use JSON::PP;

my $dir = shift // die "usage: concentrations.pl CIK-DIRECTORY\n";

# The 10-Qs and 10-Ks, by the day their period ends.
my %by_day;
for my $json (glob("$dir/submissions.json"), glob("$dir/CIK*-submissions-*.json")) {
    open my $h, '<', $json or next;
    my $j = eval { decode_json(do { local $/; <$h> }) } or next;
    my $r = $j->{filings}{recent} // $j;
    for my $i (0 .. $#{$r->{form} // []}) {
        next unless $r->{form}[$i] =~ /^10-[KQ]$/;
        (my $acc = $r->{accessionNumber}[$i]) =~ s/-//g;
        my $path = "$dir/$acc/$r->{primaryDocument}[$i]";
        my $day = $r->{reportDate}[$i] or next;
        $by_day{$day} //= $path if -f $path;
    }
}

# A document's visible text, its dashes one, its entities read.
sub text {
    my ($html) = @_;
    $html =~ s/<(script|style)\b.*?<\/\1>//gsi;
    $html =~ s/<[^>]+>/ /g;
    $html =~ s/&#160;|&nbsp;|&#xa0;|\xc2\xa0/ /gi;
    # En and em dashes alike: what separates a holding from its value.
    $html =~ s/&#8211;|&#x2013;|&#150;|\xe2\x80\x93|&#8212;|&#x2014;|&#151;|\xe2\x80\x94/\x{2013}/gi;
    $html =~ s/&#8217;|&#x2019;|&#146;|\xe2\x80\x99/'/gi;
    $html =~ s/&#8220;|&#8221;|&#x201c;|&#x201d;|&#147;|&#148;|\xe2\x80\x9c|\xe2\x80\x9d/"/gi;
    $html =~ s/&#59;|&#x3b;/;/gi;
    $html =~ s/&amp;/&/g;
    $html =~ s/\s+/ /g;
    return $html;
}

# A Rust string literal's contents.
sub quoted { my $s = shift; $s =~ s/(["\\])/\\$1/g; return $s }

print "//! Where Berkshire's equity securities are concentrated, each 10-Q and\n";
print "//! 10-K, as its investments note says it, oldest first: synthesized from\n";
print "//! the filings' text by lib's perl/concentrations.pl. Generated:\n";
print "//! regenerate rather than edit.\n\n";
print "use super::LargestHoldings;\n\n";
print "/// Each filing's LargestHoldings, oldest first: a static, in the\n/// binary's read-only data.\n";
print "pub fn largest_holdings() -> &'static [LargestHoldings] {\n    static ALL: &[LargestHoldings] = &[\n";
for my $day (sort keys %by_day) {
    open my $h, '<', $by_day{$day} or next;
    my $text = text(do { local $/; <$h> });
    close $h;
    # A holding's short name in its own parentheses ("International
    # Business Machines Corporation ("IBM")") out, so the list's are whole.
    $text =~ s/\s*\("[^"]*"\)//g;
    my @held;
    my $share;
    if ((my $s, my $list) = $text =~ /(\d+)\s*% of the aggregate fair value (?:was|is) concentrated in(.{0,800}?(?:\)|billion\.))/i) {
        # To 2024: each holding and its fair value, however listed: in
        # parentheses with semicolons, or after a colon with commas
        # ("American Express Company - $13.7 billion, Apple Inc. - ...").
        $share = $s;
        while ($list =~ /([A-Z][^;:,\$()]*?)\s*[\x{2013}-]\s*\$\s*([\d.,]+)\s*(billion|million)/g) {
            my ($name, $amount, $unit) = ($1, $2, $3);
            $amount =~ s/,//g;
            push @held, sprintf '("%s", Some(%s))', quoted($name), $amount * ($unit eq 'billion' ? 1e9 : 1e6) . '.0';
        }
        warn "$day: no holdings in \"$list\"\n" unless @held;
    } elsif ($text =~ /largest holdings at [^.]*? represented (\d+)\s*%/i) {
        # Since: the holdings named, their share together (of two dates',
        # the first: "67 % and 71 %, respectively"), no values.
        $share = $1;
        my ($names) = $text =~ /largest holdings at (?:each date|[A-Z][a-z]+ \d+, \d{4}) were (.+?)\.(?:\s+[A-Z]|$)/ or do { warn "$day: no names\n"; next };
        push @held, map { sprintf '("%s", None)', quoted($_) } split /,\s*(?:and\s+)?|\s+and\s+(?=[A-Z])/, $names;
    } else { warn "$day: no concentration\n"; next }
    my ($y, $m, $d) = split /-/, $day;
    printf "        LargestHoldings {\n            date: chrono::NaiveDate::from_ymd_opt(%d, %d, %d).unwrap(),\n", $y, $m, $d;
    printf "            share_of_fair_value: %s,\n", $share / 100;
    printf "            holdings: &[%s],\n        },\n", join(', ', @held);
}
print "    ];\n    ALL\n}\n";

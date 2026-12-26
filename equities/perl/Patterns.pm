package Patterns;
# Named regular expressions: what lib's readers match in filings' text,
# declared once, as data, in src/patterns/*.txt, which lib's Rust reads too
# (equities::patterns), and used by name (Patterns::pattern), not
# rewritten in each script nor ported by hand. Its examples are checked
# here (check) and in Rust, so the two languages agree on each.
use strict;
use warnings;
use File::Basename qw(dirname);

# The files, a domain each (core, xbrl, releases, agreements...), read in
# their names' order as Rust's build.rs concatenates them; a name is one
# across them all.
our $DIR = dirname(__FILE__) . '/../src/patterns';
our @FILES = sort glob "$DIR/*.txt";
# name => qr//, and name => [[matches (1 or 0), text]...].
our (%PATTERN, %EXAMPLES);
@FILES or die "$DIR: no patterns\n";
for my $file (@FILES) {
    open my $f, '<:encoding(UTF-8)', $file or die "$file: $!\n";
    my $last;
    while (my $line = <$f>) {
        chomp $line;
        next if $line =~ /^\s*(#|$)/;
        if ($line =~ /^([+-]) (.*)$/) {
            defined $last or die "$file:$.: an example before any pattern\n";
            push @{$EXAMPLES{$last}}, [$1 eq '+' ? 1 : 0, $2];
        } elsif ($line =~ /^([a-z_][a-z0-9_]*)\t(.+)$/) {
            die "$file:$.: $1 twice\n" if exists $PATTERN{$1};
            $PATTERN{$1} = qr/$2/;
            $last = $1;
        } else {
            die "$file:$.: neither a pattern (NAME<TAB>REGEX) nor an example (+ or -)\n";
        }
    }
    close $f;
}

# Every example's disagreement with its pattern, a line each ("" when none):
# what Rust's test asks of this side.
sub check {
    my @wrong;
    for my $name (sort keys %EXAMPLES) {
        for my $e (@{$EXAMPLES{$name}}) {
            my ($want, $text) = @$e;
            push @wrong, "$name " . ($want ? 'misses' : 'matches') . " \"$text\"" if (($text =~ $PATTERN{$name}) ? 1 : 0) != $want;
        }
    }
    return join "\n", @wrong;
}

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

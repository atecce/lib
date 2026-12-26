package Tables;
# A filing's HTML tables as text: a row a line, its cells split by tabs
# (the label, then each column's figure as filed: "6,268", "(1,234)",
# "—"), a blank line after each table. The ground the statement specs read
# (tables.pl prints it). Promoted to Rust as lib's equities::html::tables;
# the perl crate's test holds the two to the same bytes on every cached
# filing.
use strict;
use warnings;

# text(HTML): the tables, as above.
# A file's tables as text, parsed once per process: memoized by path, and
# parsed again only if the file's size or modification time changed. What
# Statement.pm and coverage.pl read (forking tables.pl reparsed a filing for
# every spec that read it), and what glued.pl keeps across its callers.
my %parsed;
our ($hits, $misses) = (0, 0);
sub file {
    my ($path) = @_;
    my @st = stat $path or die "$path: $!\n";
    my $key = "$st[7]:$st[9]";
    if (my $p = $parsed{$path}) { if ($p->[0] eq $key) { $hits++; return $p->[1] } }
    $misses++;
    open my $h, '<', $path or die "$path: $!\n";
    my $html = do { local $/; <$h> };
    $parsed{$path} = [$key, text($html)];
    return $parsed{$path}[1];
}
sub files { scalar keys %parsed }

sub text {
    my ($html) = @_;
    my $out = '';
    $html =~ s/\r//g;
    while ($html =~ m{<table\b[^>]*>(.*?)</table>}gsi) {
        my $table = $1;
        # Each row's cells with their column (counting colspans), blank
        # cells left out.
        my @rows;
        while ($table =~ m{<tr\b[^>]*>(.*?)</tr>}gsi) {
            my $row = $1;
            my (@cells, @at);
            my $column = 0;
            while ($row =~ m{<t[dh]\b([^>]*)>(.*?)</t[dh]>}gsi) {
                my ($attributes, $c) = ($1, $2);
                my $at = $column;
                $column += $attributes =~ /\bcolspan\s*=\s*["']?(\d+)/i ? $1 : 1;
                $c =~ s/<[^>]+>//g;
                $c =~ s/&#160;|&nbsp;|&#xa0;|\xc2\xa0/ /gi;
                $c =~ s/&#8217;|&#x2019;|\xe2\x80\x99/'/gi;
                $c =~ s/&#8212;|&#x2014;|\xe2\x80\x94/—/gi;
                # Windows-1252's codes, as older filings write them.
                $c =~ s/&#(39|039|145|146|8216);/'/g; $c =~ s/&#(147|148|8220|8221);/"/g;
                $c =~ s/&#150;|&#8211;/–/g; $c =~ s/&#151;/—/g;
                $c =~ s/&amp;/&/g;
                $c =~ s/\s+/ /g; $c =~ s/^ | $//g;
                next if $c eq '' || $c eq '$' || $c eq ')' || $c eq '%';
                push @cells, $c;
                push @at, $at;
            }
            next unless @cells;
            # A parenthesis split from its number: "(1,234" then ")" → "(1,234)".
            @cells = map { my $cell = $_; $cell =~ /^\([\d,.]+$/ ? "$cell)" : $cell } @cells;
            # A label's footnote marks ("Total inventories (1)") aren't its name.
            $cells[0] =~ s/(\s*\(\d\))+$// if @cells > 1;
            push @rows, [\@cells, \@at];
        }
        $out .= join("\t", @$_) . "\n" for placed(@rows);
        $out .= "\n" if @rows;
    }
    return $out;
}

# The rows as printed. A row with fewer figures than most of its table's
# has blank cells: each figure goes under its own column, a blank one
# printed empty ("Purchases of digital assets", blank this year and
# (1,500) the last, is "...\t\t(1,500)", not "...\t(1,500)"), where each
# of its cells' columns is one of those rows'. Every other row as it is.
sub placed {
    my @rows = @_;
    # The usual count of figures (cells after the label), and the columns
    # of the first row with that many.
    my %count;
    $count{ $#{ $_->[0] } }++ for grep { @{ $_->[0] } > 1 } @rows;
    my ($usual) = sort { $count{$b} <=> $count{$a} || $b <=> $a } keys %count;
    my @out;
    my ($columns) = map { [ @{ $_->[1] }[1 .. $#{ $_->[1] }] ] } grep { defined $usual && $#{ $_->[0] } == $usual } @rows;
    for my $row (@rows) {
        my ($cells, $at) = @$row;
        my $figures = $#$cells;
        if (!defined $usual || $figures < 1 || $figures >= $usual || grep { $_ == $at->[0] } @$columns) {
            push @out, [@$cells];
            next;
        }
        my %column_of;
        @column_of{@$columns} = (0 .. $#$columns);
        my @j = map { $column_of{ $at->[$_] } } 1 .. $figures;
        if (grep { !defined } @j or grep { $j[$_] <= $j[$_ - 1] } 1 .. $#j) {
            push @out, [@$cells];
            next;
        }
        my @fields = ('') x ($j[-1] + 1);
        $fields[ $j[$_ - 1] ] = $cells->[$_] for 1 .. $figures;
        push @out, [$cells->[0], @fields];
    }
    return @out;
}

1;

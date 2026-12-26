#!/usr/bin/perl
# provenance-check.pl [SRC]: every figure in lib's hand-kept tables traced to a
# document and quoted from it. The evidence files (src/*_evidence.tsv) say,
# a row a figure:
#
#   table     the table it's in (hardware: src/hardware.tsv)
#   key       that table's key for the row, its key columns joined by " / "
#   field     the column
#   value     the figure as the document prints it ("2,039", "eight", "Honda")
#   document  its id in src/documents.tsv
#   quote     the document's own words, containing the value
#   as        arithmetic taking value to the table's units ("/1000",
#             "*1000/8/2": a system's total, sparse, to one chip's dense);
#             empty: the value is the table's; "publisher": the value is
#             the row's own name (a make), quoted from a document its
#             table value (the make's parent) published
#
# Checked: each document is in documents.tsv; each value occurs in its
# quote (as a number, with or without thousands separators, or a number
# word, or, not a number, as words); the table holds value·as (to 0.1%,
# the documents' own rounding), or for words, the value itself; every
# non-empty figure of a table's figure columns has a row. With the archive
# ($DOCUMENTS, default ~/optimates/data/documents) present, also: each
# document's bytes hash to its sha256, and each quote occurs in its text
# (<sha256>.txt, whitespace as one space). Without it, those two are
# skipped, said so. Prints each problem, exits 1 if any.
use strict;
use warnings;
use utf8;
use File::Basename qw(dirname);
use Digest::SHA;
binmode STDOUT, ':utf8';

my $src = $ARGV[0] // dirname(__FILE__) . '/../src';   # another src/, for the checker's own test
my $archive = $ENV{DOCUMENTS} // "$ENV{HOME}/optimates/data/documents";
my $bad = 0;
sub problem { print "@_\n"; $bad = 1 }

# A table's figure columns: what must have evidence, where non-empty (and,
# for scale_up, non-zero: 0 is "states none").
my %figures = (
    hardware   => [qw(transistors_bn memory_gb bandwidth_tbs bf16_tflops fp8_tflops fp4_tflops watts scale_up)],
    systems    => [qw(chips kw)],
    automakers => [qw(parent)],
);
my %zero_is_none = (scale_up => 1);

# A tab-separated file's rows, its column names from the last commented
# header line with tabs before its "#!" line.
sub table {
    my ($path) = @_;
    open my $fh, '<:utf8', $path or die "$path: $!\n";
    my (@cols, @rows);
    while (my $l = <$fh>) {
        chomp $l;
        if ($l =~ /^#! /) { next }
        if ($l =~ /^# (.*\t.*)$/) { @cols = split /\t/, $1; next }
        next if $l =~ /^#|^\s*$/;
        my @f = split /\t/, $l, -1;
        push @rows, { map { $cols[$_] => $f[$_] // '' } 0 .. $#cols };
    }
    return (\@cols, \@rows);
}

my (undef, $docs) = table("$src/documents.tsv");
my %doc = map { $_->{id} => $_ } @$docs;
my $have = -d $archive;
print "provenance-check: no archive at $archive: hashes and quotes not checked\n" unless $have;
my %text;
sub text {
    my ($id) = @_;
    return $text{$id} if exists $text{$id};
    my $d = $doc{$id};
    my $bytes = "$archive/$d->{sha256}.$d->{ext}";
    if (!-e $bytes) { problem("documents.tsv: $id: $bytes missing"); return $text{$id} = undef }
    my $sha = Digest::SHA->new(256)->addfile($bytes)->hexdigest;
    problem("documents.tsv: $id: $bytes hashes to $sha") if $sha ne $d->{sha256};
    open my $fh, '<:utf8', "$archive/$d->{sha256}.txt" or do { problem("documents.tsv: $id: no text"); return $text{$id} = undef };
    local $/; my $t = <$fh>; $t =~ s/\s+/ /g;
    return $text{$id} = $t;
}

my %words = (one => 1, two => 2, three => 3, four => 4, five => 5, six => 6, seven => 7, eight => 8, nine => 9, ten => 10, eleven => 11, twelve => 12);
sub number { my ($s) = @_; my $w = $words{lc $s}; return $w if defined $w; (my $n = $s) =~ s/,//g; return $n =~ /^-?\d+(?:\.\d+)?$/ ? $n : undef }

my %evidenced;
my %tables;
for my $file (sort glob "$src/*_evidence.tsv") {
    (my $short = $file) =~ s{.*/src/}{src/};
    my (undef, $rows) = table($file);
    for my $e (@$rows) {
        my $where = "$short: $e->{table} $e->{key} $e->{field}";
        $tables{$e->{table}} //= do { my ($c, $r) = table("$src/$e->{table}.tsv"); { cols => $c, rows => $r } };
        my $t = $tables{$e->{table}};
        my ($row) = grep { join(' / ', @{$_}{ @{ key_cols($e->{table}, $t->{cols}) } }) eq $e->{key} } @{ $t->{rows} };
        problem("$where: no such row in $e->{table}.tsv"), next unless $row;
        problem("$where: no column $e->{field}"), next unless grep { $_ eq $e->{field} } @{ $t->{cols} };
        $evidenced{"$e->{table}\t$e->{key}\t$e->{field}"} = 1;
        problem("$where: document $e->{document} isn't in documents.tsv"), next unless $doc{ $e->{document} };
        my $value = number($e->{value});
        my $table = $row->{ $e->{field} };
        if (defined $value) {
            my @in = map { number($_) } ($e->{quote} =~ /(\d[\d,]*(?:\.\d+)?|\b(?:one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve)\b)/gi);
            problem("$where: $e->{value} isn't in its quote") unless grep { defined && $_ == $value } @in;
            my $want = $value;
            if (length $e->{as}) {
                problem("$where: as \"$e->{as}\"?"), next unless $e->{as} =~ m{^(?:[*/]\d+(?:\.\d+)?)+$};
                $want *= $1 eq '*' ? $2 : 1 / $2 while $e->{as} =~ m{([*/])(\d+(?:\.\d+)?)}g;
            }
            my $n = number($table);
            problem("$where: the table has \"$table\", the document $want") unless defined $n && abs($n - $want) <= 0.001 * abs($want);
        } else {
            problem("$where: \"$e->{value}\" isn't in its quote") unless index(lc $e->{quote}, lc $e->{value}) >= 0;
            if ($e->{as} eq 'publisher') {
                # The make named in its parent's own document: the table's
                # parent is the document's publisher (one name within the
                # other: "Ford" and "Ford Motor Company").
                my ($p, $t) = (lc $doc{ $e->{document} }{publisher}, lc $table);
                problem("$where: the table's parent \"$table\" didn't publish $e->{document} ($doc{ $e->{document} }{publisher})")
                    unless length $t && (index($p, $t) >= 0 || index($t, $p) >= 0);
            } else {
                problem("$where: the table has \"$table\", the document \"$e->{value}\"") unless $table eq $e->{value};
            }
        }
        if ($have) {
            my $t = text($e->{document});
            (my $q = $e->{quote}) =~ s/\s+/ /g;
            problem("$where: the quote isn't in $e->{document}: \"$q\"") if defined $t && index($t, $q) < 0;
        }
    }
}

# Every figure evidenced.
for my $name (sort keys %figures) {
    my ($cols, $rows) = table("$src/$name.tsv");
    my $key = key_cols($name, $cols);
    for my $row (@$rows) {
        my $k = join ' / ', @{$row}{@$key};
        for my $f (@{ $figures{$name} }) {
            my $v = $row->{$f} // '';
            next if $v eq '' || ($zero_is_none{$f} && $v eq '0');
            problem("src/$name.tsv: $k $f ($v) has no evidence") unless $evidenced{"$name\t$k\t$f"};
        }
    }
}
exit $bad;

# A table's key columns, from its "#! ... key=" directive.
sub key_cols {
    my ($name, $cols) = @_;
    open my $fh, '<', "$src/$name.tsv" or die;
    while (my $l = <$fh>) { if ($l =~ /^#! .*\bkey=([\d,]+)/) { return [ map { $cols->[$_ - 1] } split /,/, $1 ] } }
    return [ $cols->[0] ];
}

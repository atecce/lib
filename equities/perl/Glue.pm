package Glue;
# The glue's operations and its protocol, for whichever process serves the
# socket: glued.pl, or the Rust daemon (lib's glue crate) that answers some
# operations itself and hands the rest here, to an interpreter it holds.
# Glue::answer takes one request line and gives back the whole response.
#
# The protocol is lines of text. A request is one line: an operation and
# its arguments, separated by tabs. A response is the result's lines, then
# a line of just "."; a result line beginning with "." gets another "."
# before it (as SMTP ends a message). An error is one line beginning
# "-ERR ". Operations:
#
#   ping                     "pong"
#   tables PATH              a filing's tables, as tables.pl prints them
#   statement SPEC PATH      the rows a spec reads in a filing: "label<TAB>
#                            figure...", then "scale<TAB>N"
#   lines SPEC PATH          each row of that statement and the fields whose
#                            terms match its label, or UNREAD (lines.pl's)
#   match LABEL              every declared pattern that matches a label
#                            (Registry.pm): "source<TAB>name<TAB>regex"
#   patterns                 how many patterns each source declares
#   report ACCESSION REGEX   the path of a filing's report whose short name
#                            matches (FilingSummary.xml; never a
#                            Parenthetical one), or an error
#   elements DIR REGEX       one statement's lines by XBRL element over a
#                            company's filings (Elements.pm): "element<TAB>
#                            count<TAB>first<TAB>last<TAB>item<TAB>labels",
#                            the labels "wording (n); ..."
#   forms DIR REGEX SPEC     for each of a spec's fields, lib's items whose
#                            pattern matches every label it reads in the
#                            filings (Forms.pm): "field<TAB>labels<TAB>items"
#   mentions LIST TEXT       the companies a text names, by the SEC's list
#                            (company_tickers.json, Mentions.pm): "ticker<TAB>name"
#   labels DIR REGEX         one statement's line labels over a company's
#                            filings (ReportLabels.pm): "filings<TAB>N",
#                            then "count<TAB>first<TAB>last<TAB>label"
#   facts DIR [ACCESSION]    every figure on a filing's report pages, or on
#                            each cached filing's of a company (DIR its
#                            CACHE/CIK), as a fact (Facts.pm): "accession<TAB>
#                            form<TAB>period end<TAB>element<TAB>axis<TAB>member
#                            <TAB>start<TAB>end<TAB>months<TAB>value<TAB>unit<TAB>
#                            label<TAB>report<TAB>consolidation<TAB>filed<TAB>cik
#                            <TAB>ticker"; several axes joined by "|", the
#                            consolidation's member apart; then "#filings",
#                            "#pages read", "#pages skipped", "#cells
#                            unplaced" and "#facts", each "<TAB>N"
#   candidates               spec patterns written alike in two or more
#                            companies' specs: "regex<TAB>names"
#   stats                    the filings parsed, cache hits and misses
#   quit                     the serving process exits (the server's own)
use strict;
use warnings;
use Cwd qw(abs_path);
use File::Basename qw(dirname);
use Statement;
use Tables;
use Registry;
use ReportLabels;
use Forms;
use Elements;
use Mentions;
use Facts;

# The companies' specs, beside this module's directory.
my $companies = dirname(abs_path(__FILE__)) . "/../src/companies";

my %specs;
sub spec {
    my ($path) = @_;
    my @st = stat $path or die "$path: $!\n";
    my $s = $specs{$path};
    return $s->[1] if $s && $s->[0] == $st[9];
    $specs{$path} = [$st[9], Statement::spec($path)];
    return $specs{$path}[1];
}

my %ops = (
    ping => sub { ("pong") },
    tables => sub {
        my ($path) = @_;
        die "tables PATH\n" unless defined $path;
        return split /\n/, Tables::file($path);
    },
    statement => sub {
        my ($spec, $path) = @_;
        die "statement SPEC PATH\n" unless defined $path;
        my ($rows, $scale) = Statement::rows(spec($spec), $path);
        die "no statement\n" unless $rows;
        return ((map { join "\t", @$_ } @$rows), "scale\t$scale");
    },
    lines => sub {
        my ($spec, $path) = @_;
        die "lines SPEC PATH\n" unless defined $path;
        my $s = spec($spec);
        my ($rows) = Statement::rows($s, $path);
        die "no statement\n" unless $rows;
        return map {
            my $label = $_->[0];
            my @fields = map { $_->[0] } grep {
                my $alternatives = $_->[1];
                grep { grep { my ($re) = split /@/, $_; my ($a) = split /\s+if\s+/, $re; $label =~ /$a/ } @$_ } @$alternatives
            } @{$s->{fields}};
            join "\t", $label, $_->[1] // '', @fields ? join(', ', @fields) : 'UNREAD';
        } @$rows;
    },
    match => sub {
        my ($label) = @_;
        die "match LABEL\n" unless defined $label;
        return map { join "\t", $_->{source}, $_->{name}, $_->{regex} } Registry::matching($label, Registry::all($companies));
    },
    candidates => sub {
        return map { join "\t", $_->[0], join(' ', @{$_->[1]}) } Registry::candidates(Registry::all($companies));
    },
    patterns => sub {
        my %n;
        $n{$_->{source}}++ for Registry::all($companies);
        return map { "$_\t$n{$_}" } sort keys %n;
    },
    report => sub {
        my ($acc, $want) = @_;
        die "report ACCESSION REGEX\n" unless defined $want;
        return (ReportLabels::report($acc, $want) // die "no such report in $acc\n");
    },
    elements => sub {
        my ($dir, $want) = @_;
        die "elements DIR REGEX\n" unless defined $want;
        my ($filings, @rows) = Elements::elements($dir, $want);
        return ("filings\t$filings", map {
            my $l = $_->[5];
            join "\t", @$_[0 .. 3], $_->[4] || '-', join('; ', map { "$_ ($l->{$_})" } sort { $l->{$b} <=> $l->{$a} } keys %$l);
        } @rows);
    },
    forms => sub {
        my ($dir, $want, $spec) = @_;
        die "forms DIR REGEX SPEC\n" unless defined $spec;
        my ($filings, @rows) = Forms::forms($dir, $want, $spec);
        return ("filings\t$filings", map { join "\t", $_->[0], scalar(@{$_->[1]}), join(' ', @{$_->[2]}) || '-' } @rows);
    },
    mentions => sub {
        my ($list, $text) = @_;
        die "mentions LIST TEXT\n" unless defined $text;
        return map { join "\t", $_, Mentions::name_of($_) // '' } Mentions::mentions($text, $list);
    },
    labels => sub {
        my ($dir, $want) = @_;
        die "labels DIR REGEX\n" unless defined $want;
        my ($filings, @rows) = ReportLabels::labels($dir, $want);
        return ("filings\t$filings", map { join "\t", @$_ } @rows);
    },
    facts => sub {
        my ($dir, $acc) = @_;
        die "facts DIR [ACCESSION]\n" unless defined $dir;
        return Facts::lines($dir, $acc);
    },
    stats => sub {
        ("filings\t" . Tables::files(), "hits\t$Tables::hits", "misses\t$Tables::misses", "specs\t" . scalar(keys %specs));
    },
);

# One request line (its newline optional) to its whole response: the
# result's lines, dot-stuffed, and the closing "."; or "-ERR ...".
sub answer {
    my ($request) = @_;
    $request =~ s/\r?\n$//;
    my ($op, @args) = split /\t/, $request;
    my @out = eval {
        my $f = $ops{$op // ''} or die "no operation " . ($op // '') . "\n";
        $f->(@args);
    };
    if ($@) { (my $e = $@) =~ s/\n+$//; return "-ERR $e\n" }
    return join '', map({ (/^\./ ? ".$_" : $_) . "\n" } @out), ".\n";
}

1;

#!/usr/bin/perl
# glued.pl [SOCKET]: the domain's text glue, resident. It listens on a Unix
# domain socket (a file in a directory only its user can open: no network,
# no port, no TCP) and answers glue.pl's requests from what it keeps
# between them: each filing's tables, parsed once (Tables::file), and the
# specs it has read.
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
#   candidates               spec patterns written alike in two or more
#                            companies' specs: "regex<TAB>names"
#   stats                    the filings parsed, cache hits and misses
#   quit                     the process exits
#
# System calls stay with Bash, where the owner approves them: this process
# does only what its operations declare.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use IO::Socket::UNIX;
use IO::Select;
use Socket qw(SOCK_STREAM);
use File::Path qw(make_path);
use Statement;
use Tables;
use Registry;
use ReportLabels;
use Forms;
use Elements;
use Mentions;

# The companies' specs, beside this directory.
my $companies = "$FindBin::Bin/../src/companies";

# "--launchd": socket activation (pub.atec.glue.plist). launchd owns the
# listening socket and, on the first connection, starts this process with
# it as standard input (inetd's "wait" mode); after IDLE seconds without a
# request the process exits, its memory freed, and launchd starts it again
# on the next connection. Otherwise it makes its own socket and stays.
my $launchd = @ARGV && $ARGV[0] eq '--launchd' ? shift : undef;
my $idle = 30 * 60;
my ($server, $socket);
if ($launchd) {
    $server = IO::Socket::UNIX->new_from_fd(0, 'r') or die "glued: no socket from launchd: $!\n";
    $socket = 'launchd';
} else {
    $socket = shift // default_socket();
    (my $dir = $socket) =~ s{/[^/]+$}{};
    make_path($dir, { mode => 0700 });
    chmod 0700, $dir or die "$dir: $!\n";
    unlink $socket if -S $socket;
    $server = IO::Socket::UNIX->new(Type => SOCK_STREAM, Local => $socket, Listen => 8)
        or die "$socket: $!\n";
    chmod 0600, $socket;
}
sub default_socket {
    my $dir = ($ENV{XDG_RUNTIME_DIR} // "$ENV{HOME}/.cache") . "/glue";
    return "$dir/glue.sock";
}
print STDERR "glued: listening on $socket\n";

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
    stats => sub {
        ("filings\t" . Tables::files(), "hits\t$Tables::hits", "misses\t$Tables::misses", "specs\t" . scalar(keys %specs));
    },
);

# Under launchd, a wait for the next connection that runs out exits.
my $select = IO::Select->new($server);
while (1) {
    last if $launchd && !$select->can_read($idle);
    my $client = $server->accept or next;
    my $request = <$client>;
    next unless defined $request;
    $request =~ s/\r?\n$//;
    my ($op, @args) = split /\t/, $request;
    if (($op // '') eq 'quit') { print $client ".\n"; close $client; last }
    my @out = eval {
        my $f = $ops{$op // ''} or die "no operation " . ($op // '') . "\n";
        $f->(@args);
    };
    if ($@) { (my $e = $@) =~ s/\n+$//; print $client "-ERR $e\n" }
    else { print $client map({ (/^\./ ? ".$_" : $_) . "\n" } @out), ".\n" }
    close $client;
}
# launchd's socket is launchd's to keep.
unlink $socket unless $launchd;

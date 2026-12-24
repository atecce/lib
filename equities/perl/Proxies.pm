package Proxies;
# A company's proxy statements (DEF 14A): who governs it and what they're
# paid, read the same way for every company.
#   fetch       each proxy's main document into the EDGAR cache
#   pay         its Summary Compensation Table, found by its columns
#               (a header with Salary and Total), as [name, year, total,
#               the row's figures] (a name carried down its years' rows)
#   in_order    the people known from the company's Form 4s (People.pm),
#               in the order the proxy first names them: where their
#               biography is, and the proxy's own order (the chair, the
#               nominees, the officers)
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use HTTP::Tiny;
use JSON::PP;
use Time::HiRes qw(sleep);
use KeyMetrics;

# The company's proxies, oldest first: [filed, accession, document].
sub proxies {
    my ($dir) = @_;
    my @out;
    for my $json (grep { -f } "$dir/submissions.json", glob("$dir/CIK*-submissions-*.json")) {
        open my $f, '<', $json or next;
        my $j = decode_json(do { local $/; <$f> });
        my $r = $j->{filings} ? $j->{filings}{recent} : $j;
        for my $i (0 .. $#{ $r->{form} }) {
            next unless $r->{form}[$i] eq 'DEF 14A';
            push @out, [$r->{filingDate}[$i], $r->{accessionNumber}[$i], $r->{primaryDocument}[$i]];
        }
    }
    my %seen;
    return sort { $a->[0] cmp $b->[0] } grep { !$seen{$_->[1]}++ } @out;
}

# Each proxy's document into CACHE/CIK/<accession>/, where missing, with
# CONTACT as the SEC's User-Agent and its pace. Returns the paths, oldest
# first.
sub fetch {
    my ($contact, $dir) = @_;
    my ($cik) = $dir =~ m{(\d+)/?$};
    $cik += 0;
    my $http = HTTP::Tiny->new(agent => $contact, timeout => 60);
    my @paths;
    for my $p (proxies($dir)) {
        my (undef, $accession, $doc) = @$p;
        (my $acc = $accession) =~ s/-//g;
        my $path = "$dir/$acc/$doc";
        unless (-s $path) {
            mkdir "$dir/$acc";
            sleep 0.15;
            my $r = $http->get("https://www.sec.gov/Archives/edgar/data/$cik/$acc/$doc");
            unless ($r->{success}) { warn "$accession: $doc, HTTP $r->{status}\n"; next }
            # Whole or not at all: another reader of the cache never sees half.
            open my $o, '>', "$path.tmp.$$" or die "$path: $!\n";
            print $o $r->{content};
            close $o or die "$path: $!\n";
            rename "$path.tmp.$$", $path or die "$path: $!\n";
        }
        push @paths, $path;
    }
    return @paths;
}

# A table's rows as cells, every cell kept (blank ones too), its text
# with tags out and references undone.
sub rows_of {
    my ($table) = @_;
    my @rows;
    while ($table =~ m{<tr\b[^>]*>(.*?)</tr>}gsi) {
        my @cells = map { KeyMetrics::entities(s/<[^>]+>/ /gr) =~ s/[\s\x{a0}]+/ /gr =~ s/^\s+|\s+$//gr } $1 =~ m{<t[dh]\b[^>]*>(.*?)</t[dh]>}gsi;
        push @rows, [grep { length } @cells];
    }
    return @rows;
}

# The Summary Compensation Table: the table whose header names Salary and
# Total; each row with a year and figures, as [name, year, total,
# figures...], the name the row's own or the last named row's.
sub pay {
    my ($html) = @_;
    while ($html =~ m{<table\b[^>]*>(.*?)</table>}gsi) {
        my @rows = rows_of($1);
        my $head = join ' ', map { @$_ } @rows[0 .. ($#rows < 5 ? $#rows : 5)];
        next unless $head =~ /\bsalary\b/i && $head =~ /\btotal\b/i && $head =~ /\byear\b/i;
        my ($name, @out);
        for my $r (@rows) {
            my @c = @$r;
            next unless @c;
            my ($yi) = grep { $c[$_] =~ /^(?:19|20)\d\d$/ } 0 .. $#c;
            # A name cell runs on down its rows with the officer's title: a
            # cell that begins with a title keeps the name above it; one
            # that begins otherwise is a new officer's, the name its words
            # before the title.
            my $titles = qr/(?:officer|president|chief|chair(?:man|woman|person)?|director|counsel|secretary|vice|former|founder|co-founder|treasurer|head|general|executive|senior|evp|svp|[CE][EFOTRP]O|technoking|interim|principal)\b/i;
            if (defined $yi && $yi > 0 && $c[0] =~ /[A-Za-z]{2}/ && !($c[0] =~ /^\s*$titles/ && defined $name)) {
                ($name = $c[0]) =~ s/\s*(?:,|\(|\b$titles).*$//;
                $name = $c[0] if $name !~ /\S/;
            }
            elsif (!defined $yi && $c[0] =~ /^[A-Z][A-Za-z.'\-]+(?: [A-Z][A-Za-z.'\-]+)+/ && !grep { /\d/ } @c) { $name = $c[0]; next }
            next unless defined $yi && defined $name;
            my @figures = grep { /^\(?\$?\s*[\d,]+(?:\.\d+)?\)?$/ && !/^(?:19|20)\d\d$/ } @c[$yi + 1 .. $#c];
            next unless @figures;
            (my $total = $figures[-1]) =~ s/[\$,\s()]//g;
            push @out, [$name =~ s/\s+/ /gr, $c[$yi], $total, @figures];
        }
        return @out if @out;
    }
    return ();
}

# The proxy's visible text.
sub text {
    my ($html) = @_;
    $html =~ s/<(script|style)\b.*?<\/\1>/ /gsi;
    $html =~ s/<[^>]+>/ /g;
    return KeyMetrics::entities($html) =~ s/[\s\x{a0}]+/ /gr;
}

# The company's latest cached proxy's visible text, or undef.
sub latest_text {
    my ($dir) = @_;
    for my $p (reverse proxies($dir)) {
        (my $acc = $p->[1]) =~ s/-//g;
        open my $f, '<', "$dir/$acc/$p->[2]" or next;
        return text(do { local $/; <$f> });
    }
    return undef;
}

# A name as a proxy writes it, in reading order: the first run of
# capitalized words in `text` that are the name's words in any order (an
# initial may be left out): "NORA JOHNSON SUZANNE M", filed surname first
# with a surname of two words no rule can tell, is "Suzanne Nora Johnson".
# Undef when the proxy doesn't name them so.
sub reading_order {
    my ($text, $name) = @_;
    my $key = sub { join ' ', sort map { lc s/\.$//r } grep { length s/\.$//r > 1 } @_ };
    my @w = split ' ', $name;
    my $want = $key->(@w);
    my $full = grep { length s/\.$//r > 1 } @w;
    return undef if $full < 2;
    our %words;
    my $words = $words{$text} //= [split /[^A-Za-z.'\-]+/, $text];
    for my $i (0 .. $#$words) {
        # Runs of the name's length, an initial between allowed.
        for my $n ($full, $full + 1) {
            my @run = @$words[$i .. ($i + $n - 1 > $#$words ? $#$words : $i + $n - 1)];
            # Capitalized, and written as a name, not a heading in capitals.
            next unless @run == $n && !grep { !/^[A-Z]/ } @run;
            next if grep { length s/\.$//r > 1 && !/[a-z]/ } @run;
            next unless $key->(@run) eq $want && length($run[0] =~ s/\.$//r) > 1;
            return join ' ', @run;
        }
    }
    return undef;
}

# The people (`names`: CIK => [names as filed, "First M Last"]) in the
# order the proxy first names them: [cik, name as found, offset]. A name
# is found as "First Last" (middle initial or not).
sub in_order {
    my ($html, $names) = @_;
    my $t = text($html);
    my @found;
    for my $cik (keys %$names) {
        my $best;
        for my $n (@{ $names->{$cik} }) {
            my @w = split ' ', $n;
            next unless @w >= 2;
            my ($first, $last) = ($w[0], $w[-1] =~ /^(?:Jr|Sr|II|III|IV)\.?$/ && @w > 2 ? $w[-2] : $w[-1]);
            next if length $first < 2 || length $last < 2;
            if ($t =~ /\b\Q$first\E(?:\s+[A-Z]\.?)?\s+\Q$last\E\b/i) {
                $best = [$cik, substr($t, $-[0], $+[0] - $-[0]), $-[0]] if !$best || $-[0] < $best->[2];
            }
        }
        push @found, $best if $best;
    }
    return sort { $a->[2] <=> $b->[2] } @found;
}

1;

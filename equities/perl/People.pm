package People;
# A company's people from its insiders' Form 4s: each reporting owner by
# the CIK the SEC gives them (a person's, the same at every company they
# serve: their career's thread), the names they're filed under, their
# roles at the company with the first and last day a Form 4 shows them
# in it, and their deeds (each Form 4's trades, with the filing as their
# source). A role's predecessor is who held it before (the same title,
# the latest to leave before this one began). people_rs.pl writes them as
# lib's Person statics; fetch() fills the cache from EDGAR.
use strict;
use warnings;
use JSON::PP;
use Time::HiRes qw(sleep);

# CONTENT into PATH whole or not at all (a temporary file renamed over
# it): another reader of the cache never sees half a file.
sub spew {
    my ($path, $content) = @_;
    open my $o, '>', "$path.tmp.$$" or die "$path: $!\n";
    print $o $content;
    close $o or die "$path: $!\n";
    rename "$path.tmp.$$", $path or die "$path: $!\n";
}

# The XML of each Form 4 in the company's submissions.json (the recent
# page), into CACHE/CIK/form4/ACCESSION.xml, those not there yet; paced
# under the SEC's rate, with its contact header. Returns how many fetched.
sub fetch {
    my ($dir, $cik, $contact) = @_;
    require HTTP::Tiny;
    my $http = HTTP::Tiny->new(agent => $contact, timeout => 30);
    my $sub = "$dir/submissions.json";
    my $r = $http->get(sprintf("https://data.sec.gov/submissions/CIK%010d.json", $cik));
    spew($sub, $r->{content}) if $r->{success};
    open my $f, '<', $sub or die "$sub: $!\n";
    my $recent = decode_json(do { local $/; <$f> })->{filings}{recent};
    close $f;
    mkdir "$dir/form4";
    my $n = 0;
    for my $i (0 .. $#{$recent->{form}}) {
        next unless $recent->{form}[$i] =~ /^4(\/A)?$/;
        (my $acc = $recent->{accessionNumber}[$i]) =~ s/-//g;
        my $path = "$dir/form4/$acc.xml";
        next if -s $path;
        (my $doc = $recent->{primaryDocument}[$i]) =~ s{^xsl[^/]+/}{};
        sleep 0.15;
        my $x = $http->get("https://www.sec.gov/Archives/edgar/data/$cik/$acc/$doc");
        next unless $x->{success};
        spew($path, $x->{content});
        $n++;
    }
    return $n;
}

sub value {
    my ($s, $tag) = @_;
    my ($v) = $s =~ m{<$tag>\s*(?:<value>)?\s*([^<]*?)\s*(?:</value>)?\s*</$tag>}s;
    return $v;
}

# "SEIFERT THOMAS J", "Kramer Douglas James" as "Thomas J Seifert",
# "Douglas James Kramer": EDGAR writes the last name first, in any case;
# each part of a hyphenated name capitalized ("Graham-Cumming").
sub person_name {
    my ($n) = @_;
    $n =~ s/&amp;/&/g;
    my @w = map { join '-', map { ucfirst lc } split /-/ } split /\s+/, $n;
    # A suffix ("ROBERTSON DONALD F JR") stays last: "Donald F Robertson Jr".
    my @suffix;
    unshift @suffix, pop @w while @w > 2 && $w[-1] =~ /^(Jr|Sr|Ii|Iii|Iv)\.?$/i;
    s/^(Ii|Iii|Iv)$/uc $1/e for @suffix;
    return join ' ', (@w < 2 ? @w : (@w[1 .. $#w], $w[0])), @suffix;
}

# Whether a reporting owner is a company or a fund, not a person (NVIDIA
# Corp as a 10% owner): left to the companies (daemons of their own, later).
sub entity { $_[0] =~ /\b(corp|corporation|inc|llc|l\.?p|ltd|limited|trust|fund|partners|holdings|capital|management|group|plc|aggregator)\.?$/i || $_[0] =~ /\(/ }

# A role as its title says it, so a role's holders line up: "Chief
# Executive Officer", "President and CEO" as "CEO".
sub role {
    my ($t) = @_;
    return 'CEO' if $t =~ /\bchief executive\b|\bCEO\b/i;
    return 'CFO' if $t =~ /\bchief financial\b|\bCFO\b/i;
    return 'COO' if $t =~ /\bchief operating\b|\bCOO\b/i;
    return 'CTO' if $t =~ /\bchief technology\b|\bCTO\b/i;
    return 'General Counsel' if $t =~ /general counsel|chief legal/i;
    return 'Chief Accounting Officer' if $t =~ /chief accounting|principal accounting/i;
    return 'President' if $t =~ /^president$/i;
    # Otherwise as titled, the same whatever its case or "&" ("PRESIDENT &amp;
    # BOARD CO-CHAIR", "President and Board Co-Chair").
    (my $s = $t) =~ s/&amp;|&/and/g;
    $s =~ s/\s+/ /g;
    $s = join ' ', map { $_ eq 'and' || $_ eq 'of' ? $_ : join '-', map { /^(evp|svp|vp|gm|cio|cmo|cpo|cro|ciso|hr),?$/ ? uc : ucfirst lc } split /-/ } split / /, lc $s;
    return $s;
}

# One Form 4's trades as a line (the open market's first), and whether
# under a Rule 10b5-1 plan.
sub trades {
    my ($xml) = @_;
    my (%shares, %dollars, @order);
    for my $t ($xml =~ m{<nonDerivativeTransaction>(.*?)</nonDerivativeTransaction>}gs) {
        my $code = value($t, 'transactionCode') // next;
        my $s = value($t, 'transactionShares') // 0;
        my $p = value($t, 'transactionPricePerShare') // 0;
        push @order, $code unless exists $shares{$code};
        $shares{$code} += $s;
        $dollars{$code} += $s * ($p =~ /^[\d.]+$/ ? $p : 0);
    }
    my %rank = (P => 0, S => 1, A => 2, M => 3, F => 4, G => 5);
    my $n = sub { my $v = sprintf '%.0f', shift; 1 while $v =~ s/^(\d+)(\d{3})/$1,$2/; $v };
    my @parts;
    for my $c (sort { ($rank{$a} // 9) <=> ($rank{$b} // 9) } @order) {
        my ($s, $d) = ($shares{$c}, $dollars{$c});
        next unless $s > 0;
        my $at = $d > 0 ? sprintf(' at $%.2f', $d / $s) : '';
        push @parts, $c eq 'P' ? "bought " . $n->($s) . " shares$at"
                   : $c eq 'S' ? "sold " . $n->($s) . " shares$at"
                   : $c eq 'A' ? "awarded " . $n->($s) . " shares"
                   : $c eq 'M' ? "exercised options for " . $n->($s) . " shares"
                   : $c eq 'F' ? $n->($s) . " shares withheld for taxes"
                   : $c eq 'G' ? "gave " . $n->($s) . " shares"
                   : $n->($s) . " shares (code $c)";
    }
    my $plan = $xml =~ m{<aff10b5One>\s*(?:1|true)\s*</aff10b5One>}i ? ' (under a 10b5-1 plan)' : '';
    return @parts ? join('; ', @parts) . $plan : undef;
}

# The company's people from the cached Form 4s: { owner CIK => { names =>
# {name => n}, roles => {role => [first, last]}, deeds => [[day, line, url]] } },
# and the roles' predecessors: { "CIK|role" => predecessor's CIK }.
sub people {
    my ($dir, $cik) = @_;
    my %p;
    for my $path (sort glob "$dir/form4/*.xml") {
        open my $f, '<', $path or next;
        my $xml = do { local $/; <$f> };
        close $f;
        my $day = value($xml, 'periodOfReport') // next;
        my ($acc) = $path =~ m{/(\d+)\.xml$};
        for my $o ($xml =~ m{<reportingOwner>(.*?)</reportingOwner>}gs) {
            my $who = value($o, 'rptOwnerCik') or next;
            $who += 0;
            my $name = value($o, 'rptOwnerName') or next;
            next if entity($name);
            my $q = $p{$who} //= { names => {}, roles => {}, deeds => [] };
            $q->{names}{person_name($name)}++;
            my @roles;
            push @roles, role(value($o, 'officerTitle') // 'Officer') if (value($o, 'isOfficer') // '') =~ /^(1|true)$/i;
            push @roles, 'Director' if (value($o, 'isDirector') // '') =~ /^(1|true)$/i;
            push @roles, '10% owner' if (value($o, 'isTenPercentOwner') // '') =~ /^(1|true)$/i;
            for my $r (@roles) {
                my $span = $q->{roles}{$r} //= [$day, $day];
                $span->[0] = $day if $day lt $span->[0];
                $span->[1] = $day if $day gt $span->[1];
            }
            if (my $line = trades($xml)) {
                push @{$q->{deeds}}, [$day, $line, "https://www.sec.gov/Archives/edgar/data/$cik/$acc/"];
            }
        }
    }
    # A role's predecessor: of the others who held it, the one whose last
    # day in it is the latest before this one's first.
    my %pred;
    for my $who (keys %p) {
        for my $r (keys %{$p{$who}{roles}}) {
            next if $r eq 'Director' || $r eq '10% owner';
            my $from = $p{$who}{roles}{$r}[0];
            my ($best, $best_last);
            for my $other (keys %p) {
                next if $other == $who;
                my $span = $p{$other}{roles}{$r} or next;
                next unless $span->[1] lt $from;
                ($best, $best_last) = ($other, $span->[1]) if !defined $best_last || $span->[1] gt $best_last;
            }
            $pred{"$who|$r"} = $best if defined $best;
        }
    }
    return (\%p, \%pred);
}

# A person's career across companies: the SEC's ownership page for their
# CIK (own-disp?action=getowner), each company they've filed as an
# insider of, its CIK, the latest day of a report and the relationship;
# cached under CACHE/owners/CIK.html (fetched when missing, with the
# SEC's contact header and its pace). [[name, cik, last day, relationship]...]
sub career {
    my ($root, $who, $contact) = @_;
    my $path = "$root/owners/$who.html";
    if (!-s $path && defined $contact) {
        require HTTP::Tiny;
        mkdir "$root/owners";
        sleep 0.15;
        my $r = HTTP::Tiny->new(agent => $contact, timeout => 30)
            ->get(sprintf "https://www.sec.gov/cgi-bin/own-disp?action=getowner&CIK=%010d", $who);
        spew($path, $r->{content}) if $r->{success};
    }
    open my $f, '<', $path or return ();
    my $html = do { local $/; <$f> };
    close $f;
    my ($table) = $html =~ m{Ownership Reports for Issuers:(.*?)</table>}s or return ();
    my @out;
    while ($table =~ m{<tr><td valign='top'><a[^>]*>([^<]*)</a></td>\s*<td><a[^>]*>(\d+)</a></td>\s*<td>([\d-]+)</td>\s*<td>([^<]*)</td>}gs) {
        my ($name, $cik, $day, $rel) = ($1, $2 + 0, $3, $4);
        $name =~ s/&amp;/&/g;
        $rel =~ s/\s+/ /g; $rel =~ s/^\s+|\s+$//g;
        push @out, [$name, $cik, $day, $rel];
    }
    return @out;
}

# Each company's ticker by its CIK, from the SEC's list (company_tickers.json).
sub tickers_by_cik {
    my ($root) = @_;
    open my $f, '<', "$root/company_tickers.json" or return {};
    my $j = decode_json(do { local $/; <$f> });
    close $f;
    my %t;
    for my $k (sort { $a <=> $b } keys %$j) { $t{$j->{$k}{cik_str} + 0} //= $j->{$k}{ticker} }
    return \%t;
}

# The company's people as Rust (companies/<ticker>/people.rs): a static
# Person per CIK, a role's predecessor a reference to another's, and
# PEOPLE, those in office most recently first.
sub rust {
    my ($dir, $cik, $contact) = @_;
    my ($p, $pred) = people($dir, $cik);
    my $q = sub { my $s = shift; $s =~ s/\\/\\\\/g; $s =~ s/"/\\"/g; "\"$s\"" };
    my $date = sub { my ($y, $m, $d) = split /-/, shift; sprintf 'chrono::NaiveDate::from_ymd_opt(%d, %d, %d).unwrap()', $y, $m, $d };
    my $last = sub { my $x = $p->{$_[0]}; (sort { $b cmp $a } map { $_->[1] } values %{$x->{roles}})[0] // '' };
    my @order = sort { $last->($b) cmp $last->($a) || $a <=> $b } grep { %{$p->{$_}{roles}} } keys %$p;
    # Names in their own script, the standard, before the filings' (people_names.txt).
    my %standard;
    (my $table = __FILE__) =~ s{[^/]+$}{people_names.txt};
    if (open my $t, '<', $table) {
        while (<$t>) {
            next if /^#/ || !/\S/;
            chomp;
            my ($c, $native, $romanized) = split /\t/;
            $standard{$c + 0} = [$native, split /;\s*/, $romanized // ''];
        }
    }
    my $out = "//! The company's people from its insiders' Form 4s (perl/People.pm):\n"
            . "//! generated, regenerate rather than edit (perl/people_rs.pl).\n\n"
            . "use crate::person::{Deed, Person, Post, Role};\n\n"
            . "/// Its people, those in office most recently first.\n"
            . "pub static PEOPLE: &[&Person] = &[" . join(', ', map { "&P$_" } @order) . "];\n";
    (my $root = $dir) =~ s{/[^/]+/?$}{};
    my $tickers = tickers_by_cik($root);
    # Names in reading order from the company's latest proxy, where it names
    # them so (Proxies::reading_order: a surname of two words the filings'
    # order hides), before the filings' order.
    require Proxies;
    my $proxy = Proxies::latest_text($dir);
    for my $who (@order) {
        my $x = $p->{$who};
        my @names = sort { $x->{names}{$b} <=> $x->{names}{$a} || $a cmp $b } keys %{$x->{names}};
        if (defined $proxy) {
            my ($read) = grep { defined } map { Proxies::reading_order($proxy, $_) } @names;
            @names = ($read, grep { $_ ne $read } @names) if defined $read;
        }
        if (my $s = $standard{$who}) {
            my %given = map { $_ => 1 } @$s;
            @names = (@$s, grep { !$given{$_} } @names);
        }
        $out .= "\npub static P$who: Person = Person {\n    cik: $who,\n"
              . "    names: &[" . join(', ', map { $q->($_) } @names) . "],\n    roles: &[\n";
        for my $r (sort { $x->{roles}{$a}[0] cmp $x->{roles}{$b}[0] || $a cmp $b } keys %{$x->{roles}}) {
            my ($from, $to) = @{$x->{roles}{$r}};
            my $pr = $pred->{"$who|$r"};
            $out .= "        Role { title: " . $q->($r) . ", from: " . $date->($from) . ", to: " . $date->($to)
                  . ", predecessor: " . (defined $pr && %{$p->{$pr}{roles}} ? "Some(&P$pr)" : 'None') . " },\n";
        }
        $out .= "    ],\n    deeds: &[\n";
        for my $d (sort { $a->[0] cmp $b->[0] || $a->[2] cmp $b->[2] } @{$x->{deeds}}) {
            $out .= "        Deed { date: " . $date->($d->[0]) . ", desc: " . $q->($d->[1]) . ", source: " . $q->($d->[2]) . " },\n";
        }
        # Their career: every company they've filed as an insider of, the
        # latest first.
        $out .= "    ],\n    career: &[\n";
        for my $c (sort { $b->[2] cmp $a->[2] || $a->[0] cmp $b->[0] } career($root, $who, $contact)) {
            my ($name, $ic, $day, $rel) = @$c;
            my $t = $tickers->{$ic};
            $out .= "        Post { issuer: " . $q->($name) . ", issuer_cik: $ic, ticker: " . (defined $t ? "Some(" . $q->($t) . ")" : 'None')
                  . ", last: " . $date->($day) . ", relationship: " . $q->($rel) . " },\n";
        }
        $out .= "    ],\n};\n";
    }
    return $out;
}

1;

package ReportLabels;
# One statement's line labels over a company's filings, for writing its
# spec (report_labels.pl, glued's "labels"): in every cached filing (an
# accession directory with FilingSummary.xml), the report whose short name
# matches a regex (case-insensitive; a "Parenthetical" one never), its
# statement's table (the first: XBRL's definitions follow it), footnote
# marks dropped; per label, how many filings print it and its first and
# last period end, most common first: the fields a struct needs, and which
# are Options. Headers (the report's title, its dates) are left out.
use strict;
use warnings;
use Tables;

my %month = (Jan => 1, Feb => 2, Mar => 3, Apr => 4, May => 5, Jun => 6, Jul => 7, Aug => 8, Sep => 9, Oct => 10, Nov => 11, Dec => 12);

# "Sep", "30", "2026" as "2026-09-30".
sub day {
    my ($m, $d, $y) = @_;
    return undef unless defined $m && $month{$m};
    return sprintf "%04d-%02d-%02d", $y, $month{$m}, $d;
}

# The report in an accession directory whose short name matches $want.
sub report {
    my ($acc, $want) = @_;
    my $summary = "$acc/FilingSummary.xml";
    return undef unless -f $summary;
    open my $s, '<', $summary or return undef;
    my $xml = do { local $/; <$s> };
    close $s;
    while ($xml =~ m{<Report\b.*?<HtmlFileName>([^<]+)</HtmlFileName>.*?<ShortName>([^<]+)</ShortName>.*?</Report>}gs) {
        my ($f, $name) = ($1, $2);
        next if $name =~ /parenthetical/i;
        return "$acc/$f" if $name =~ /$want/i && -f "$acc/$f";
    }
    return undef;
}

# (filings, [count, first, last, label]...), most common first.
sub labels {
    my ($dir, $want) = @_;
    die "no such directory: $dir\n" unless -d $dir;
    my (%count, %first, %last);
    my $filings = 0;
    for my $acc (glob "$dir/*") {
        my $file = report($acc, $want) or next;
        my ($text) = split /\n\s*\n/, Tables::file($file);
        next unless defined $text;
        my $end = day($text =~ /\b([A-Z][a-z]{2})\.? (\d{1,2}), (\d{4})\b/) // '?';
        $filings++;
        my %seen;
        for my $line (split /\n/, $text) {
            my ($label) = split /\t/, $line;
            next unless defined $label;
            $label =~ s/\s*\[\d+\]\s*$//;
            $label =~ s/^\s+|\s+$//g;
            next if $label eq '' || $seen{$label}++;
            # The report's title row and the column dates.
            next if $label =~ / - USD \(\$\)/ || $label =~ /^[A-Z][a-z]{2}\.? \d{1,2}, \d{4}$/;
            $count{$label}++;
            $first{$label} = $end if !defined $first{$label} || $end lt $first{$label};
            $last{$label} = $end if !defined $last{$label} || $end gt $last{$label};
        }
    }
    my @rows = map { [$count{$_}, $first{$_}, $last{$_}, $_] } sort { $count{$b} <=> $count{$a} || $a cmp $b } keys %count;
    return ($filings, @rows);
}

1;

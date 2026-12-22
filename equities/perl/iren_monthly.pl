#!/usr/bin/perl
# iren_monthly.pl CACHE/1878848: IREN's monthly investor updates (its 6-Ks'
# and 8-Ks' 99 exhibits, 2022 to mid-2025, when it went quarterly) as Rust,
# for companies/iren/monthly.rs: each month's operating figures (the Key
# Metrics table's first column, the installed fleet and its efficiency, the
# Childress power price, the megawatts operating) and its data centers
# table (each site's megawatts, hashrate and status). Energy used is then
# arithmetic in Rust: average operating hashrate times efficiency is the
# power drawn. A month reported twice (a revision) is the later report's.
# Warnings to standard error.
use strict;
use warnings;

my ($dir) = @ARGV;
die "usage: iren_monthly.pl CACHE/1878848\n" unless defined $dir && -d $dir;

my %month_of = (january => 1, february => 2, march => 3, april => 4, may => 5, june => 6, july => 7,
                august => 8, september => 9, october => 10, november => 11, december => 12);

sub text {
    my ($file) = @_;
    open my $h, '<', $file or return '';
    my $t = do { local $/; <$h> };
    $t =~ s/<[^>]+>/ /g;
    $t =~ s/&#160;|&nbsp;/ /g;
    $t =~ s/&amp;/&/g;
    $t =~ s/&gt;/>/g;
    $t =~ s/&lt;/</g;
    $t =~ s/&#8217;/'/g;
    $t =~ s/&#\d+;/ /g;
    $t =~ s/\s+/ /g;
    return $t;
}

# A figure as a number: "$32.6m" 32.6, "($8.6m)" -8.6, "1,896" 1896.
sub number {
    my ($s) = @_;
    return undef unless defined $s;
    my $neg = $s =~ /^\(/;
    $s =~ s/[^\d.]//g;
    return undef unless length $s && $s =~ /\d/;
    return $neg ? -$s : $s + 0;
}

my (%months, %filed);
for my $file (sort glob "$dir/*/*.htm") {
    next if $file =~ m{/R\d+\.htm$|/index\.htm$};
    my $t = text($file);
    # The month: its Key Metrics table's first column ("Jun-22"), as every
    # update has it; else the sentence naming it.
    my %abbr = (jan => 1, feb => 2, mar => 3, apr => 4, may => 5, jun => 6, jul => 7, aug => 8, sep => 9, oct => 10, nov => 11, dec => 12);
    my $month;
    if ($t =~ /Key metrics\s*\d?\s+(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)-(\d{2})\b/i) { $month = sprintf '20%02d-%02d', $2, $abbr{lc $1} }
    elsif ($t =~ /monthly (?:investor )?update for (January|February|March|April|May|June|July|August|September|October|November|December) (\d{4})/i) { $month = sprintf '%04d-%02d', $2, $month_of{lc $1} }
    next unless $month && $t =~ /Average operating hashrate/i;
    my ($acc) = $file =~ m{/(\d{18})/};
    # The later filing's, where a month is reported twice.
    next if $filed{$month} && $filed{$month} gt $acc;
    $filed{$month} = $acc;
    my %m = (month => $month, accession => $acc);
    # The Key Metrics table: each label, then this month's figure first; in
    # EH/s and $ millions (from late 2024), or PH/s and US$'000 (before).
    # Read from the table on (not the highlights, or a footnote's "average
    # operating hashrate (1.347 EH/s)").
    my ($km) = $t =~ /(Key metrics.*)/is;
    # Three month columns (from February 2024), the month first; or one.
    my $columns = $km =~ /^Key metrics\s*\d?\s+\w{3}-\d\d\s+\w{3}-\d\d/i ? 3 : 1;
    if ($km =~ /Average operating hashrate \(PH\/s\)\s*\d?\s+([\d,.]+)/i) { $m{operating_ehs} = number($1) / 1000 }
    elsif ($km =~ /Average operating hashrate(?: \(EH\/s\))?\s*\d?\s+([\d.]+)\s*(?:EH\/s)?/i) { $m{operating_ehs} = number($1) }
    ($m{btc_mined}) = map { number($_) } $km =~ /Bitcoin mined\s*\d?\s+([\d,]+)/i;
    # Energy used, where the update reports it ("Renewable energy usage
    # (MW)"): after its footnote marks ("5,6"), three months; with one month
    # column, a chart's oldest first, so the month's is the last; with
    # three, the table's, the month's first.
    if ($km =~ /energy usage \(MW\)\s*((?:[\d,*]+\s*)+)/i) {
        my @n = grep { /^[\d,]+$/ } split /\s+/, $1;
        if (@n >= 3) {
            my @v = @n[-3 .. -1];
            $m{usage_mw} = number($columns == 3 ? $v[0] : $v[2]);
        }
    }
    # Its blocks, each with its own revenue and electricity lines: Bitcoin
    # mining's (from its hashrate to its margin, or to the next block) and
    # AI cloud services'.
    my ($mining) = $km =~ /(Average operating hashrate.*?(?:Hardware profit margin|Revenue per Bitcoin|AI Cloud Services|Corporate|$))/i;
    my ($ai) = $km =~ /(AI Cloud Services revenue.*?(?:Hardware profit margin|Bitcoin Mining|$))/i;
    for ([$mining, 'mining'], [$ai, 'ai']) {
        my ($block, $k) = @$_;
        next unless defined $block;
        if ($block =~ /(?:Mining revenue|AI Cloud Services revenue|Revenue)\s*\d?\s+\$([\d,.]+)m/i) { $m{"${k}_revenue_m"} = number($1) }
        elsif ($block =~ /(?:Mining revenue|AI Cloud Services revenue|Revenue) \(US\$'000\)\s*\d?\s+([\d,]+)/i) { $m{"${k}_revenue_m"} = number($1) / 1000 }
        if ($block =~ /Electricity costs?\s*\d?\s+(\(\$[\d,.]+m\))/i) { $m{"${k}_electricity_m"} = -number($1) }
        elsif ($block =~ /Electricity costs? \(US\$'000\)\s*\d?\s+(\(?[\d,]+\)?)/i) { $m{"${k}_electricity_m"} = abs(number($1)) / 1000 }
    }
    # Installed: "28 EH/s (15 J/TH) installed", or "40EH/s Installed Hashrate".
    if ($t =~ /([\d.]+)\s*EH\/s\s*\(([\d.]+)\s*J\/TH\)\s*installed/i) { @m{qw(installed_ehs j_per_th)} = ($1, $2) }
    elsif ($t =~ /([\d.]+)\s*EH\/s\s*Installed/i) { $m{installed_ehs} = $1 }
    ($m{j_per_th}) = $t =~ /best-in-class efficiency \(([\d.]+)\s*J\/TH\)/i unless defined $m{j_per_th};
    ($m{j_per_th}) = $t =~ /\b([\d.]+)\s*J\/TH\b/i unless defined $m{j_per_th};
    ($m{childress_c_kwh}) = $t =~ /([\d.]+)\s*c\/kWh(?: Childress)/i;
    ($m{childress_c_kwh}) = $t =~ /Childress (?:electricity cost|power price)\)?\D{0,20}?([\d.]+)\s*c\/kWh/i unless defined $m{childress_c_kwh};
    # The company's megawatts operating, not a site's ("Childress update
    # (0.6 EH/s, 20MW operating / 80MW under construction)").
    ($m{mw_operating}) = map { number($_) } $t =~ /(?<!EH\/s, )(?<![\d,])([\d,]+)\s*MW (?:operating|Data Center Capacity)(?! \/)/i;
    ($m{gpus}) = map { number($_) } $t =~ /([\d,]+) NVIDIA (?:H100|H200|A100|H100 & H200)/;
    # The data centers table: "Name (Region, Country) MW EH/s ... Status".
    my @sites;
    if ($t =~ /Data Center Capacity \(MW\)(.*?)(?:Total Operating & Construction|Additional Pipeline|Monthly (?:Investor )?Update \d|$)/s) {
        my $table = $1;
        # Each site's anchor, "Name (Region, Country) MW [EH/s]"; what lies
        # between it and the next (timing, then status) is its own.
        my @found;
        while ($table =~ /([A-Z][A-Za-z .'-]+?(?: Phase [\d -]+?)?) \(([A-Za-z .]+), ([A-Za-z .]+)\) ([\d,]+)(?: ([\d.]+)\b)?/g) {
            push @found, { name => $1, region => $2, country => $3, mw => $4, ehs => $5, start => $-[0], end => $+[0] };
        }
        my $statuses = qr/Operating|Under construction|Connection underway|Development|Energized|Complete|Timing Status|Status|Total/;
        # The previous row's status, read into a name: taken off it, and
        # given back to that row.
        for my $f (@found) {
            $f->{prefix} = '';
            $f->{prefix} .= "$1 " while $f->{name} =~ s/^($statuses)\s+//;
        }
        for my $i (0 .. $#found) {
            my $f = $found[$i];
            my $site = $f->{name};
            my $to = $i < $#found ? $found[$i + 1]{start} : length $table;
            my $rest = substr($table, $f->{end}, $to - $f->{end}) . ($i < $#found ? " $found[$i + 1]{prefix}" : '');
            my ($status) = $rest =~ /.*\b(Operating|Under construction|Connection underway|Development|Energized)\b/i;
            # A timing year ("2025") read as hashrate isn't one.
            my $ehs = defined $f->{ehs} && $f->{ehs} < 1000 ? $f->{ehs} : undef;
            push @sites, { site => $site, region => $f->{region}, country => $f->{country}, mw => number($f->{mw}), ehs => $ehs, status => $status // '' };
        }
    }
    $m{sites} = \@sites;
    $months{$month} = \%m;
}

die "$dir: no monthly updates\n" unless %months;
sub opt { defined $_[0] ? "Some($_[0]_f64)" : 'None' }
sub opt_str { defined $_[0] && length $_[0] ? "Some(\"$_[0]\")" : 'None' }

print <<'RS';
//! IREN's monthly investor updates (its 6-Ks' and 8-Ks' 99 exhibits, from
//! 2022 until it reported quarterly in mid-2025), each month's operating
//! figures and its data centers as reported. Generated: regenerate rather
//! than edit (perl/iren_monthly.pl).

/// A month's operating figures, as its update reports them (None where it
/// doesn't).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Month {
    /// The month (its first day).
    pub month: chrono::NaiveDate,
    /// Average operating hashrate (EH/s): what ran, after curtailment.
    pub operating_ehs: Option<f64>,
    /// Installed hashrate at month end (EH/s), and its efficiency (J/TH).
    pub installed_ehs: Option<f64>,
    pub j_per_th: Option<f64>,
    /// Bitcoin mined.
    pub btc_mined: Option<f64>,
    /// Bitcoin mining's revenue and net electricity costs (millions of US
    /// dollars; net of demand response credits).
    pub mining_revenue_m: Option<f64>,
    pub mining_electricity_m: Option<f64>,
    /// AI cloud services' revenue and electricity costs (millions).
    pub ai_revenue_m: Option<f64>,
    pub ai_electricity_m: Option<f64>,
    /// The Childress, Texas power price (US cents per kWh).
    pub childress_c_kwh: Option<f64>,
    /// Energy used, as the update reports it ("Renewable energy usage",
    /// average MW over the month).
    pub usage_mw: Option<f64>,
    /// Data center capacity operating at month end (MW).
    pub mw_operating: Option<f64>,
    /// GPUs for AI cloud services.
    pub gpus: Option<f64>,
}

/// A data center as a month's update lists it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub month: chrono::NaiveDate,
    pub site: &'static str,
    pub region: &'static str,
    pub country: &'static str,
    pub mw: Option<f64>,
    pub ehs: Option<f64>,
    pub status: Option<&'static str>,
}

RS
my $date = sub { my ($y, $m) = split /-/, $_[0]; "chrono::NaiveDate::from_ymd_opt($y, " . ($m + 0) . ", 1).unwrap()" };
print "/// Every month reported, oldest first.\npub fn months() -> &'static [Month] {\n    static ALL: std::sync::LazyLock<Vec<Month>> = std::sync::LazyLock::new(|| vec![\n";
for my $k (sort keys %months) {
    my $m = $months{$k};
    printf "        Month { month: %s, operating_ehs: %s, installed_ehs: %s, j_per_th: %s, btc_mined: %s, mining_revenue_m: %s, mining_electricity_m: %s, ai_revenue_m: %s, ai_electricity_m: %s, childress_c_kwh: %s, usage_mw: %s, mw_operating: %s, gpus: %s },\n",
        $date->($k), map { opt($m->{$_}) } qw(operating_ehs installed_ehs j_per_th btc_mined mining_revenue_m mining_electricity_m ai_revenue_m ai_electricity_m childress_c_kwh usage_mw mw_operating gpus);
    warn "$k: no operating hashrate\n" unless defined $m->{operating_ehs};
}
print "    ]);\n    &ALL\n}\n\n";
print "/// Each month's data centers, oldest month first.\npub fn sites() -> &'static [Site] {\n    static ALL: std::sync::LazyLock<Vec<Site>> = std::sync::LazyLock::new(|| vec![\n";
for my $k (sort keys %months) {
    for my $s (@{$months{$k}{sites}}) {
        printf "        Site { month: %s, site: \"%s\", region: \"%s\", country: \"%s\", mw: %s, ehs: %s, status: %s },\n",
            $date->($k), $s->{site}, $s->{region}, $s->{country}, opt($s->{mw}), opt($s->{ehs}), opt_str($s->{status});
    }
}
print "    ]);\n    &ALL\n}\n";
printf STDERR "%d months, %s to %s\n", scalar(keys %months), (sort keys %months)[0], (sort keys %months)[-1];

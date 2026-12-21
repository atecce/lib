#!/usr/bin/perl
# proxies.pl [--fetch CONTACT] CACHE/CIK: a company's proxy statements
# (Proxies.pm), the latest first: its Summary Compensation Table (each
# named officer's total by year) and the people known from its Form 4s
# (People.pm) in the order it names them. With --fetch, the proxies not
# cached are fetched first, with CONTACT as the SEC's User-Agent.
use strict;
use warnings;
use FindBin;
use lib $FindBin::Bin;
use Proxies;
use People;

my $contact;
if (@ARGV && $ARGV[0] eq '--fetch') { shift; $contact = shift }
my $dir = shift or die "usage: proxies.pl [--fetch CONTACT] CACHE/CIK\n";
my @paths = $contact ? Proxies::fetch($contact, $dir)
          : grep { -s } map { my ($f, $a, $d) = @$_; (my $x = $a) =~ s/-//g; "$dir/$x/$d" } Proxies::proxies($dir);
die "$dir: no proxies cached (--fetch CONTACT)\n" unless @paths;

my ($cik) = $dir =~ m{(\d+)/?$};
my ($people) = People::people($dir, $cik + 0);
my %names = map { $_ => [keys %{ $people->{$_}{names} }] } keys %$people;
for my $path (reverse @paths) {
    open my $f, '<', $path or next;
    my $html = do { local $/; <$f> };
    my ($acc) = $path =~ m{/(\d+)/[^/]+$};
    my @pay = Proxies::pay($html);
    my @order = Proxies::in_order($html, \%names);
    printf "== %s: %d pay rows, %d of %d known people named\n", $acc, scalar @pay, scalar @order, scalar keys %names;
    printf "  pay  %-32s %s  %s\n", substr($_->[0], 0, 32), $_->[1], $_->[2] for @pay;
    printf "  %2d. %s\n", $_ + 1, $order[$_][1] for 0 .. ($#order < 14 ? $#order : 14);
}

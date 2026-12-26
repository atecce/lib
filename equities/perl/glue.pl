#!/usr/bin/perl
# glue.pl OPERATION [ARGUMENT...]: one request to glued.pl, over its Unix
# domain socket (GLUE_SOCKET, or glued.pl's default), its response on
# standard output; exits 1 on "-ERR", 2 if glued.pl isn't listening.
# glued.pl documents the operations and the protocol; glue-install.sh
# installs it socket activated, started by the first request.
use strict;
use warnings;
use IO::Socket::UNIX;
use Socket qw(SOCK_STREAM);
use File::Spec;

my @request = @ARGV or die "usage: glue.pl OPERATION [ARGUMENT...]\n";
# An argument naming a file here goes as its absolute path: glued.pl runs
# elsewhere (launchd starts it in /).
$_ = File::Spec->rel2abs($_) for grep { -e } @request[1 .. $#request];
my $path = $ENV{GLUE_SOCKET} // (($ENV{XDG_RUNTIME_DIR} // "$ENV{HOME}/.cache") . "/glue/glue.sock");
my $s = IO::Socket::UNIX->new(Type => SOCK_STREAM, Peer => $path)
    or do { print STDERR "glue: nothing listening on $path (start glued.pl)\n"; exit 2 };
print $s join("\t", @request), "\n";
while (my $line = <$s>) {
    if ($line =~ /^-ERR (.*)/) { print STDERR "glue: $1\n"; exit 1 }
    last if $line eq ".\n";
    $line =~ s/^\.//;
    print $line;
}

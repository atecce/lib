#!/usr/bin/perl
# glued.pl [SOCKET]: the domain's text glue, resident. It listens on a Unix
# domain socket (a file in a directory only its user can open: no network,
# no port, no TCP) and answers glue.pl's requests from what it keeps
# between them: each filing's tables, parsed once (Tables::file), and the
# specs it has read. The operations and the protocol are Glue.pm's; this
# file is the serving: the socket, launchd's activation, "quit".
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
use Glue;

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

# Under launchd, a wait for the next connection that runs out exits.
my $select = IO::Select->new($server);
while (1) {
    last if $launchd && !$select->can_read($idle);
    my $client = $server->accept or next;
    my $request = <$client>;
    next unless defined $request;
    if ($request =~ /^quit\r?\n?$/) { print $client ".\n"; close $client; last }
    print $client Glue::answer($request);
    close $client;
}
# launchd's socket is launchd's to keep.
unlink $socket unless $launchd;

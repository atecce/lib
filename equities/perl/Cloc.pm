package Cloc;
# cloc (Al Danial's line counter, github.com/AlDanial/cloc) called in this
# interpreter rather than run as a command: its script loaded by `do` with
# its arguments in @ARGV, its report (--json) written to a temporary file and
# returned. From Rust through the perl crate:
#
#     perl.require("Cloc")?; perl.call("Cloc::json", &["equities/src"])?
#
# cloc is a program, not a module: it calls exit when it's done or refuses,
# so exit is turned into a die for the length of the call and caught here.
# Where it is: CLOC_SCRIPT (the Perl script itself) and CLOC_LIB (the
# folder of its bundled modules, Regexp::Common and Algorithm::Diff), else
# Homebrew's (brew install cloc).

use strict;
use warnings;
use File::Temp qw(tempfile);

my $exiting = 'Cloc: exit';

# The script and its modules' folder: from the environment, else the newest
# Homebrew cloc.
sub installed {
    my $script = $ENV{CLOC_SCRIPT};
    my $lib = $ENV{CLOC_LIB};
    unless ($script) {
        my @found = sort glob '/opt/homebrew/Cellar/cloc/*/libexec/bin/cloc';
        die "Cloc: no cloc (brew install cloc, or set CLOC_SCRIPT)\n" unless @found;
        $script = $found[-1];
        ($lib = $script) =~ s{/bin/cloc$}{/lib/perl5} unless $lib;
    }
    die "Cloc: $script isn't there\n" unless -f $script;
    return ($script, $lib);
}

# The JSON report cloc writes for these paths, with any further cloc
# options among them (`--include-lang=Rust`, `--not-match-f=filed\.rs$`).
sub json {
    my @args = @_;
    my ($script, $lib) = installed();
    my ($fh, $out) = tempfile('cloc-XXXXXX', TMPDIR => 1, SUFFIX => '.json', UNLINK => 1);
    close $fh;
    local @INC = (defined $lib ? ($lib) : (), @INC);
    local @ARGV = ('--quiet', '--json', "--out=$out", @args);
    # $0 is left alone: setting it writes the process's argv, which in an
    # embedded interpreter is the few bytes it was started with (a crash).
    no warnings 'redefine';
    local *CORE::GLOBAL::exit = sub { die "$exiting\n" };
    # A second call compiles cloc's subs again; its own `use warnings` says
    # so for each one. Those warnings, and only those, are dropped.
    my $warn = $SIG{__WARN__};
    local $SIG{__WARN__} = sub {
        return if $_[0] =~ /^Subroutine \S+ redefined at \Q$script\E/;
        $warn ? $warn->(@_) : warn @_;
    };
    my $ok = do $script;
    my $failure = $@;
    die "Cloc: $failure" if $failure && $failure ne "$exiting\n";
    die "Cloc: couldn't read $script: $!\n" if !defined $ok && !$failure && $!;
    open my $in, '<', $out or die "Cloc: no report ($out): $!\n";
    local $/;
    my $report = <$in>;
    close $in;
    die "Cloc: an empty report for @args\n" unless defined $report && length $report;
    return $report;
}

1;

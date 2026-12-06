#!/usr/bin/perl
# Return on token: what Claude Code sessions spent, by the language of the
# work. Reads session transcripts (~/.claude/projects/*/*.jsonl, or those
# given) and splits each session at its commits: the tokens of every step
# since the last commit are that commit's cost, and the commit is Rust,
# Swift, both, or other by the paths its `git add` named. A step's tokens
# are its output (written, thinking included), its new input (sent fresh or
# written to the cache) and its cache reads (cheap, counted apart).
#
#     tokens/tokens.pl [TRANSCRIPT...]
#
# Also: per step, the tokens of steps that touched one language only, and
# the build and test runs of each and how many failed.
use strict;
use warnings;
use JSON::PP;
use List::Util qw(sum);

my @files = @ARGV ? @ARGV : glob("$ENV{HOME}/.claude/projects/*/*.jsonl");

sub lang_of_paths {
    my $s = shift // '';
    my $rust = $s =~ m{\.rs\b|Cargo\.(toml|lock)|(^|\s)(src|apple|data|protogen|equities|stats|tokens)(/|\s|$)};
    my $swift = $s =~ m{\.swift\b|\.pbxproj|\.entitlements|(^|\s)(Sources|Tests|Equities|KeybaseLibrary)(/|\s|$)|Package\.swift};
    return $rust && $swift ? 'both' : $rust ? 'rust' : $swift ? 'swift' : 'other';
}

my (%commits, %cost, %cache, @per, %step_n, %step_out, %step_in, %runs, %fails, %kind);
for my $file (@files) {
    open my $f, '<', $file or next;
    my ($spent, $cached) = (0, 0);
    my %pending;    # tool_use id => language of a commit awaiting its result
    while (<$f>) {
        my $j = eval { decode_json($_) } or next;
        my $m = $j->{message} // {};
        my $c = $m->{content};
        next unless ref $c eq 'ARRAY';
        if (($j->{type} // '') eq 'assistant' && (my $u = $m->{usage})) {
            my $new = ($u->{output_tokens} // 0) + ($u->{input_tokens} // 0) + ($u->{cache_creation_input_tokens} // 0);
            $spent += $new;
            $cached += $u->{cache_read_input_tokens} // 0;
            my %touch;
            for my $p (grep { $_->{type} eq 'tool_use' } @$c) {
                my $i = $p->{input} // {};
                my $s = join ' ', grep { defined } $i->{command}, $i->{file_path};
                $touch{rust}++ if $s =~ /\.rs\b|\bcargo\b|Cargo\.toml|library\.sh|apple\/src/;
                $touch{swift}++ if $s =~ /\.swift\b|\bswift (build|test)|xcodebuild|pbxproj/;
                my $cmd = $i->{command} // '';
                if ($cmd =~ /\bcargo (build|test|run)\b|library\.sh/) { $kind{$p->{id}} = 'rust' }
                elsif ($cmd =~ /\bswift (build|test)\b|xcodebuild/) { $kind{$p->{id}} = 'swift' }
                if ($cmd =~ /git commit/ && $cmd =~ /git add ([^\n]*?)(?:&&|;|$)/m) { my $paths = $1; $pending{$p->{id}} = lang_of_paths($paths) }
            }
            if (keys %touch == 1) {
                my ($l) = keys %touch;
                $step_n{$l}++;
                $step_out{$l} += $u->{output_tokens} // 0;
                $step_in{$l} += ($u->{input_tokens} // 0) + ($u->{cache_creation_input_tokens} // 0);
            }
        }
        for my $p (grep { $_->{type} eq 'tool_result' } @$c) {
            my $id = $p->{tool_use_id} // '';
            my $out = ref $p->{content} eq 'ARRAY' ? join('', map { $_->{text} // '' } @{$p->{content}}) : ($p->{content} // '');
            if (my $l = delete $kind{$id}) {
                $runs{$l}++;
                $fails{$l}++ if $out =~ /^error(\[E\d+\])?:|: error:|Undefined symbols|FAILED|panicked/m;
            }
            if (my $l = delete $pending{$id}) {
                next if $p->{is_error} || $out =~ /nothing to commit|^error|fatal:/m;
                $commits{$l}++; $cost{$l} += $spent; $cache{$l} += $cached;
                push @per, [$l, $spent];
                ($spent, $cached) = (0, 0);
            }
        }
    }
}

sub median { my @s = sort { $a <=> $b } @_; @s ? $s[$#s / 2] : 0 }
printf "%d transcript(s)\n\nCommits, and the tokens since the one before:\n", scalar @files;
printf "  %-6s %4s %12s %10s %10s %14s\n", qw(lang commits new-tokens mean median cache-reads);
for my $l (qw(rust swift both other)) {
    next unless $commits{$l};
    my @mine = map { $_->[1] } grep { $_->[0] eq $l } @per;
    printf "  %-6s %4d %12d %10.0f %10d %14d\n", $l, $commits{$l}, $cost{$l}, $cost{$l} / $commits{$l}, median(@mine), $cache{$l};
}
print "\nSteps that touched one language only:\n";
for my $l (sort keys %step_n) {
    printf "  %-6s %5d steps, %5.0f output and %5.0f new input tokens a step\n", $l, $step_n{$l}, $step_out{$l} / $step_n{$l}, $step_in{$l} / $step_n{$l};
}
print "\nBuild and test runs:\n";
for my $l (sort keys %runs) {
    printf "  %-6s %5d runs, %4d failed (%.0f%%)\n", $l, $runs{$l}, $fails{$l} // 0, 100 * ($fails{$l} // 0) / $runs{$l};
}

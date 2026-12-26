#!/bin/zsh
# glue-install.sh: installs pub.atec.glue (the Rust glued, socket
# activated) as this user's launch agent: glued built from this checkout's
# glue crate into ~/.local/bin, the plist filled in with this home, this
# directory (the Perl modules glued holds, for the operations it doesn't
# answer in Rust) and glued's path, the socket's directory made private
# (0700), the agent loaded again if it was. glue.pl then reaches glued at
# ~/.cache/glue/glue.sock, which launchd starts on the first connection.
# Rerun it after a change to the glue crate; a change to the Perl modules
# needs only glued's next start (glue.pl quit).
set -euo pipefail
perldir=${0:A:h}
agent=$HOME/Library/LaunchAgents/pub.atec.glue.plist
cargo install -q --path $perldir/../../glue --root $HOME/.local
glued=$HOME/.local/bin/glued
mkdir -p -m 700 $HOME/.cache/glue && chmod 700 $HOME/.cache/glue
mkdir -p $HOME/Library/Logs
sed -e "s|HOME/|$HOME/|g" -e "s|PERLDIR/|$perldir/|g" -e "s|GLUED|$glued|g" $perldir/pub.atec.glue.plist > $agent
plutil -lint $agent
launchctl bootout gui/$(id -u)/pub.atec.glue 2>/dev/null || true
launchctl bootstrap gui/$(id -u) $agent
echo "pub.atec.glue loaded: $agent ($glued)"

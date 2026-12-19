#!/bin/zsh
# glue-install.sh: installs pub.atec.glue (glued.pl, socket activated) as
# this user's launch agent: the plist filled in with this home and this
# directory, the socket's directory made private (0700), the agent loaded
# again if it was. glue.pl then reaches glued.pl at ~/.cache/glue/glue.sock,
# which launchd starts on the first connection.
set -euo pipefail
perldir=${0:A:h}
agent=$HOME/Library/LaunchAgents/pub.atec.glue.plist
mkdir -p -m 700 $HOME/.cache/glue && chmod 700 $HOME/.cache/glue
mkdir -p $HOME/Library/Logs
sed -e "s|HOME/|$HOME/|g" -e "s|PERLDIR/|$perldir/|g" $perldir/pub.atec.glue.plist > $agent
plutil -lint $agent
launchctl bootout gui/$(id -u)/pub.atec.glue 2>/dev/null || true
launchctl bootstrap gui/$(id -u) $agent
echo "pub.atec.glue loaded: $agent"

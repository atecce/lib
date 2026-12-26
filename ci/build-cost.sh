#!/bin/zsh
# What a build costs on this Mac: one row a run in ci/build-cost.tsv, so
# machines and commits can be compared. Times in seconds: a build with
# nothing to do, after a line added to a leaf file (clouds.rs) and to a
# generated table (orcl/filed.rs), the library's tests built and run.
# Each edit is a comment line appended and taken out again: the tree ends
# as it began. The machine's thermal state (pmset's CPU speed limit) before
# and after says whether it was throttled.
#
#     ci/build-cost.sh [NOTE]
set -e
zmodload zsh/datetime
cd ${0:A:h:h}
tsv=ci/build-cost.tsv
[[ -s $tsv ]] || print -r "date	model	performance_cores	efficiency_cores	memory_gb	commit	limit_before	noop	leaf	generated	test_build	test_run	limit_after	note" > $tsv

# The CPU speed limit in percent (100 when not throttled).
limit() { pmset -g therm 2>/dev/null | awk -F'= *' '/CPU_Speed_Limit/ { print $2; found=1 } END { if (!found) print 100 }' }

# Seconds a command takes, to two places; its output away.
seconds() {
  local t0=$EPOCHREALTIME
  "$@" >/dev/null 2>&1 || { print -u2 "build-cost.sh: failed: $*"; exit 1 }
  printf '%.2f' $(( EPOCHREALTIME - t0 ))
}

# A build after a comment line appended to FILE, which is then restored.
edited() {
  local file=$1; shift
  local keep=$(mktemp)
  cp -p $file $keep
  print "// build-cost.sh $EPOCHREALTIME" >> $file
  local t; t=$(seconds "$@") || { cp -p $keep $file; rm -f $keep; exit 1 }
  cp -p $keep $file; rm -f $keep
  print $t
}

print -u2 "build-cost.sh: warming up"
seconds cargo build -p equities >/dev/null
seconds cargo test -p equities --lib --no-run >/dev/null

before=$(limit)
noop=$(seconds cargo build -p equities)
leaf=$(edited equities/src/clouds.rs cargo build -p equities)
generated=$(edited equities/src/companies/orcl/filed.rs cargo build -p equities)
test_build=$(edited equities/src/clouds.rs cargo test -p equities --lib --no-run)
test_run=$(seconds cargo test -p equities --lib)
after=$(limit)

print -r "$(date +%Y-%m-%dT%H:%M)	$(sysctl -n hw.model)	$(sysctl -n hw.perflevel0.physicalcpu)	$(sysctl -n hw.perflevel1.physicalcpu 2>/dev/null || print 0)	$(( $(sysctl -n hw.memsize) / 1073741824 ))	$(git rev-parse --short HEAD)	$before	$noop	$leaf	$generated	$test_build	$test_run	$after	${1:-}" | tee -a $tsv
# The restored files' times changed: build once more, untimed, so the
# target folder is left as warm as it was found.
cargo build -q -p equities >/dev/null 2>&1

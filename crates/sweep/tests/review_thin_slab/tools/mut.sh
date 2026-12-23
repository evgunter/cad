#!/bin/bash
# mut.sh <mutant> <label> [filters...] : apply, run, revert
S=/tmp/claude-0/s/036296655378/scratchpad
m=$1; label=$2; shift 2
cd $S/wt && git checkout -q -- crates/topo && python3 $S/mutant.py $m && git diff --stat -- crates/topo | tail -1 > $S/out/$label.diffstat
$S/run.sh $label "$*"
cd $S/wt && git checkout -q -- crates/topo

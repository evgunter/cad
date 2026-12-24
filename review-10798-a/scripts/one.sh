#!/bin/bash
# one.sh BIN MUT FILTERS...
S=/tmp/claude-0/s/549516795007/scratchpad; T=/home/user/review-a-target/debug/deps
b=$1; m=$2; shift 2
case $b in g1) d=geom; x=geom-2140a651ebdb6fa9;; g2) d=geom; x=all-53902142607bb482;; b1) d=geom-brep; x=geom_brep-77446cb3664f3a0e;; b2) d=geom-brep; x=all-6c8457985657de8a;; esac
cd /home/user/cad/crates/$d; [ $m = none ] || export M10798=$m
timeout 110 $T/$x --test-threads 1 "$@" > $S/mut/$b.$m 2>&1; echo "$b $m exit $? : $(grep '^test result' $S/mut/$b.$m | cut -c1-60) $(grep -oE '^test .* FAILED' $S/mut/$b.$m | sed 's/^test //;s/ \.\.\. FAILED//' | tr '\n' ' ')"

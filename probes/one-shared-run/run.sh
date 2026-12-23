#!/bin/bash
# osr-run.sh <tag> <test>; env passes through
S=/tmp/claude-0/s/349997682571/scratchpad; cd /home/user/cad/crates/sweep
n=${2##*::}; L=$S/osr/$1-$n.log; rm -f $L
s=$(date +%s); OSR_LOG=$L RUST_MIN_STACK=16777216 timeout ${T:-540} $(cat $S/osr-bin) --exact "$2" --include-ignored --nocapture > $S/osr/$1-$n.out 2>&1
echo "$1 $n exit=$? $(( $(date +%s)-s ))s $(grep -c '^SOLID.* RED ' $L) red / $(grep -c '^SOLID' $L) solids"

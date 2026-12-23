#!/bin/bash
# branchrun.sh <name> <sha> <scan file> <cap s> <threads>: traced build of a gate-based head, then the named tests, first refusal passed over
S=/tmp/claude-0/s/804891962778/scratchpad; n=$1; W=/home/user/census-$n; T=/home/user/census-target-$n
[ -d $W ] || git -C /home/user/cad worktree add -q --detach $W $2; cd $W; git checkout -q -f $2; rm -rf local-scripts
python3 $S/port_trace.py $W || exit 1
[ -d $T ] || cp -r /home/user/census-target-9827t $T
sed "s#census-target-9827t#census-target-$n#; s#/home/user/census-9827t/#$W/#g" /home/user/census-env-9827t.sh > /home/user/census-env-$n.sh
. /home/user/census-env-$n.sh; export CARGO_BUILD_JOBS=3
cargo test --offline --no-run -p sweep --test all > $S/build-$n.log 2>&1
grep -q "Executable tests/all" $S/build-$n.log || { grep -A8 "^error" $S/build-$n.log | head -60; echo BUILD FAILED; exit 1; }
cd $S; sed "s#build-9827t.log#build-$n.log#; s#census-target-9827t/#census-target-$n/#; s#/home/user/census-9827t/#$W/#; s#corners.tsv#corners-$n.tsv#" scan9t.py > scan-$n.py
python3 scan-$n.py $3 $5 $4 r-$n.jsonl > r-$n.log 2>&1; tail -n1 r-$n.log

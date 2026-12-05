#!/bin/bash
cd /home/user/cad-clean
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3
until grep -q "^done" /home/user/rv/k/four.txt; do sleep 10; done
out=/home/user/rv/k/five.txt; : > $out
git checkout -- .
run(){ n=$1; shift; "$@" > /home/user/rv/k/5$n.log 2>&1; echo "$n rc=$? $(grep -E '^error' /home/user/rv/k/5$n.log | sort | uniq -c | head -4 | tr '\n' ';' | cut -c1-300) $(tail -1 /home/user/rv/k/5$n.log | cut -c1-90)" >> $out; }
for d in demos/tour demos/wild benches; do (cd $d && CARGO_TARGET_DIR=/home/user/tgt-demo run $(basename $d) cargo build --all-targets); done
CARGO_TARGET_DIR=/home/user/tgt-mut run ws cargo check --workspace --all-targets
CARGO_TARGET_DIR=/home/user/tgt-mut run wsprobe cargo check --workspace --all-targets --features probe
echo done >> $out

#!/bin/bash
# usage: run.sh <mutant> [nextest filter args...]   (in the probe worktree; one at a time)
m=$1; shift
W=/home/user/probe
cd $W
files="crates/topo/src/splitting/parallel_face.rs crates/topo/src/splitting/rules.rs crates/topo/src/cover.rs crates/topo/src/boolean/carrier_pair/verdict.rs crates/topo/src/boolean/mod.rs crates/topo/src/boolean/glue.rs"
for f in $files; do cp $f $f.r2orig; done
( cd /home/user/probes/mutants && python3 $m.py $W ) || { echo "MUTANT $m DID NOT APPLY"; for f in $files; do mv $f.r2orig $f; touch $f; done; exit 1; }
export CARGO_TARGET_DIR=/home/user/tgt/probe CARGO_BUILD_JOBS=1
start=$(date +%s)
cargo nextest run --profile ci -p topo --no-fail-fast "$@" > /home/user/logs/mut-$m.log 2>&1
rc=$?
for f in $files; do mv $f.r2orig $f; touch $f; done
echo "MUTANT $m exit=$rc secs=$(( $(date +%s) - start ))" | tee -a /home/user/logs/mutants.txt
grep -E "^\s+(FAIL|SIGABRT|SIGSEGV|TIMEOUT)" /home/user/logs/mut-$m.log | sort -u | sed 's/^/   /' | cut -c1-230 >> /home/user/logs/mutants.txt
grep -E "Summary|error(\[|:)" /home/user/logs/mut-$m.log | head -5 | sed 's/^/   /' >> /home/user/logs/mutants.txt

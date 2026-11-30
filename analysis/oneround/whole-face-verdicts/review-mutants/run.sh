#!/usr/bin/env bash
# One mutant: apply, build, run topo's ci profile and sweep's split rows, restore.
m=$1; cd /home/user/cad
python3 /home/user/mut/$m.py || { echo "APPLY FAILED" > /home/user/mut/$m.out; exit 1; }
export CARGO_TARGET_DIR=/home/user/tgt/head CAD_TOLERANCE_EPS=1e-9
cargo nextest run --profile ci -p topo --no-fail-fast > /home/user/mut/$m.topo.log 2>&1
cargo nextest run --profile ci -p sweep --no-fail-fast -E "test(/split|apex|graze|knife|socket|plane_through/)" > /home/user/mut/$m.sweep.log 2>&1
git checkout -- crates/topo/src
{ grep -E "^\s+(FAIL|SIGABRT)|Summary|^error" /home/user/mut/$m.topo.log | sort -u; grep -E "^\s+(FAIL|SIGABRT)|Summary|^error" /home/user/mut/$m.sweep.log | sort -u; } > /home/user/mut/$m.out
echo DONE >> /home/user/mut/$m.out

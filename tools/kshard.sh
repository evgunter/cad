#!/usr/bin/env bash
# kshard.sh <tree> <target dir> <log>: ci.yml's kernel shard build, timed.
. /root/work/kshard.env
cd "$1"; export RUSTC_WORKSPACE_WRAPPER=$PWD/scripts/rustc-test-crates-opt0.sh CARGO_TARGET_DIR=$2
( TIMEFORMAT='wall %R user %U sys %S'; time cargo build --timings --tests -p sweep -p topo -p test-utils ) > "$3" 2>&1
echo "exit $?" >> "$3"

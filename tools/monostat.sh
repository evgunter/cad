#!/usr/bin/env bash
# monostat.sh <tree> <target dir> <crate> <out dir>: rustc's count of what the crate's library generates code for.
. /root/work/kshard.env; export RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=$2; mkdir -p "$4"; cd "$1"
cargo rustc -p "$3" --lib -- -Zdump-mono-stats="$4" -Zdump-mono-stats-format=json -Ztime-passes 2>&1 | tail -90 > "$4/log"

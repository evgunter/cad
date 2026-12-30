#!/usr/bin/env bash
# abtopo.sh <target base> <tree base> <tree new> <rounds>: topo's library compiled alone in each tree in turn; user seconds.
. /root/work/kshard.env; export CARGO_TARGET_DIR=$1
for r in $(seq 1 "$4"); do for t in "$2" "$3"; do cd "$t"; touch crates/topo/src/lib.rs
 /usr/bin/env bash -c "time cargo rustc -q -p topo --lib" 2>&1 | grep -E 'real|user|error' | tr '\n' ' '; echo "$t"; done; done

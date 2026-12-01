#!/bin/bash
# usage: run-sweep-probe.sh <worktree> <filter> [eps]
w=$1; f=$2; eps=${3:-}
cd /home/user/$w
export CARGO_TARGET_DIR=/home/user/tgt/$w
if [ -n "$eps" ]; then export CAD_TOLERANCE_EPS=$eps; fi
cargo test -p sweep --test all "$f" -- --nocapture --test-threads=1 2>&1 | grep -E "^PROBE|test result|^error|panicked|FAILED|failed|SIGKILL" | cut -c1-400

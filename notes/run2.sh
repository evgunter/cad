#!/bin/bash
# run.sh <log> <nextest args>: the gate's build profile, detached; ends with "DONE <status>"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/lane-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_MIN_STACK=8388608
cd /home/user/cad
L=/tmp/claude-0/s/180141680748/scratchpad/$1; shift
cargo nextest run --no-fail-fast --profile ci "$@" > $L 2>&1
echo "DONE $?" >> $L

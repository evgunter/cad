#!/bin/bash
# runt.sh <tag> <pkg> [HOLD]
R=~/.local/share/cad-work/review-cone-held; cd $R/held
export CARGO_TARGET_DIR=$R/target-held-test CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
[ -n "$3" ] && export HOLD=$3
cargo nextest run --cargo-profile dev --profile ci --no-fail-fast -j 3 --failure-output never --status-level fail --final-status-level fail -p $2 > $R/logs/t-$1.log 2>&1; echo EXIT $? >> $R/logs/t-$1.log

#!/bin/bash
export CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only CARGO_PROFILE_TEST_STRIP=debuginfo CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off
S=/tmp/claude-0/-home-user-cad/48d423c1-293f-54ee-a7dc-c0dd191d0909
cd "$1" && CARGO_TARGET_DIR="$2" cargo nextest run --profile ci --ignore-default-filter -p geom-brep -p topo -E 'test(/recourse_roster::/)' --no-fail-fast --no-capture > $S/logs/roster-$3.log 2>&1; echo "rc=$?" >> $S/logs/roster-$3.log

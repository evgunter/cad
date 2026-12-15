#!/bin/bash
# build base and head sweep tests under the probe.yml env, then run the candidate tests at 1e-12
export CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only CARGO_PROFILE_TEST_STRIP=debuginfo
export CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off
export RUST_MIN_STACK=8388608
filter=$(sed 's/^/test(=/; s/$/)/' /home/user/rv-scratch/cand7.txt | paste -sd'|')
for side in base headclean; do
  cd /home/user/rv-$side
  export RUSTC_WORKSPACE_WRAPPER=/home/user/rv-$side/scripts/rustc-test-crates-opt0.sh CAD_OPT0_LOG=/home/user/rv-scratch/opt0-$side.log
  export CARGO_TARGET_DIR=/home/user/rv-target-ci-$side
  cargo nextest run -p sweep --profile ci --no-run > /home/user/rv-scratch/ci12-$side-build.out 2>&1
  CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --profile ci --no-fail-fast --ignore-default-filter -E "$filter" > /home/user/rv-scratch/ci12-$side.out 2>&1
  echo "done $side rc=$?" >> /home/user/rv-scratch/ci12.status
done

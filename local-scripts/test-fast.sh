#!/usr/bin/env bash
# Fast local test runs: libraries at opt-1 and integration-test binaries at
# opt-0, as ci.yml's test job builds them (scripts/rustc-test-crates-opt0.sh),
# with debug-assertions and overflow-checks still ON (fail-loud
# postconditions keep their teeth).
#
# opt-2 -> opt-1 ON 2026-08-25, following ci.yml's test job. This
# script's contract is "reproduce the hosted configuration locally", so it
# tracks that setting rather than holding an opinion of its own. It is also
# the better trade for what this script is FOR: a three-arm sweep that day
# (3489 tests, all green at every level) put opt-1 within 3% of opt-2's
# execution for 58% of its build penalty, and a local loop pays the build
# far more often than CI does. ci.yml's OPT LEVEL note is the argument.
# Measured 2026-08-12: full workspace suite 558.7s -> 130.0s (2791 tests,
# 4.30x), interval config 691.7s -> 301.6s (3001 tests, 2.29x). First run
# pays a one-time rebuild (~7 min cold); after that the opt-2 artifacts
# are cached and only your diff recompiles.
#
# SUPERSEDES the original 2026-07-21 row ("75s -> 4.9s, 807 tests", 15x).
# That figure is stale, not wrong-at-the-time: the suite has since grown
# to 2791 tests and 558.7s at opt-0 — 3.5x the test count but 7.4x the
# wall — so the tests added since are less compute-bound than the ones
# that motivated it. Quoting 15x today overstates the win by ~3.5x.
#
# This mirrors ci.yml's `test` job (opt-1, the per-PR gate), not
# nightly.yml's `full-suite` (opt-2). The CI level was opt-2 from #449
# (2026-08-12), which reversed the #52/#53 "opt 2 is net-slower on CI"
# verdict once its premises expired — #179/#387 took the workspace from
# 261 test binaries to 14, and test execution grew to ~79% of run wall;
# hosted critical path 1065s -> 840s. It became opt-1 on 2026-08-25, when
# the same arithmetic was applied to the level nobody had measured. Full
# write-ups: docs/GENERICS-BUILD-COST.md and docs/perf-data/opt-level/.
#
# THE TIMINGS ABOVE ARE opt-0 -> opt-2 READINGS and are left as taken.
#
#   * the OPT-LEVEL VERDICT — which level the tree should run, and the
#     opt-0/opt-N execution ratio the argument turns on — has a recorded
#     history in docs/perf-data/opt-level/ (append-only, one JSON per run;
#     no job writes to it). Read that history before arguing from this
#     paragraph.
#   * the ABSOLUTE SECONDS above are one developer box's wall clock on a
#     suite whose size moves. Nothing
#     goes red when they age — one of them already did, and says so in place
#     two paragraphs up, which is the pattern to copy rather than the figure.
#
# GENERICS-BUILD-COST.md is the third thing here and IS a dated write-up
# with no register behind it. What this script SETS is matched by hand to
# ci.yml's test job — its opt level, its lto, and the same RUSTC_WORKSPACE_WRAPPER —
# and nothing checks the two agree, so a drifted timing
# costs a reader accuracy, and a drifted opt level costs the script its
# whole contract; the second is the one to check when you touch either.
#
# Usage: local-scripts/test-fast.sh [cargo test args...]
#   e.g. local-scripts/test-fast.sh --workspace
#        local-scripts/test-fast.sh --workspace --features probe
#        CAD_TOLERANCE_EPS=1e-9 local-scripts/test-fast.sh --workspace
set -euo pipefail
# Queue through the machine-wide build-slot semaphore (width-1 mutex
# by default — measured faster than concurrent; see with-build-slot.sh).
if [ -z "${BUILD_SLOT_HELD:-}" ]; then
  exec "$(dirname "$0")/with-build-slot.sh" -- "$0" "$@"
fi
export CARGO_PROFILE_DEV_OPT_LEVEL=1
export CARGO_PROFILE_TEST_OPT_LEVEL=1
# Without this, opt-level 1 runs ThinLTO inside every crate, as ci.yml says.
export CARGO_PROFILE_DEV_LTO=off
export CARGO_PROFILE_TEST_LTO=off
RUSTC_WORKSPACE_WRAPPER="$(cd "$(dirname "$0")/.." && pwd)/scripts/rustc-test-crates-opt0.sh"
export RUSTC_WORKSPACE_WRAPPER
# Opt-0 frames need a larger test thread stack (the wrapper says why).
export RUST_MIN_STACK=8388608
exec cargo test "$@"

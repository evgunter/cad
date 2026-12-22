#!/usr/bin/env bash
# Time the asks beside what two faces share (`topo::clearance::part_distance`)
# on the two rows of
# work/embed/the-part-ask-costs-twenty-to-thirty-times-mains-walk-on-a-vertex-alone-pair-and-a-needle-tip.md:
# `topo`'s ignored `rest_rows::time_the_asks_beside_what_faces_share_on_two_rows`, at the gate's build
# (opt-level 1, line tables), PASSES times, keeping each row's fastest
# pass. Each line: the row's seconds, the asks' readings' seconds, and per
# kind of reading how many and their seconds; the rest of the row is the
# walk and the build of its bodies.
#
#   local-scripts/time-part-asks.sh
#
# Set CARGO_TARGET_DIR to your lane's own; PASSES (default 3) and
# CAD_TOLERANCE_EPS pass through.
set -euo pipefail

passes="${PASSES:-3}"
export CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
export CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only
export CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off CARGO_INCREMENTAL=0

cargo test -p topo --lib --no-run >&2
for pass in $(seq "$passes"); do
  cargo test -q -p topo --lib -- --exact rest_rows::time_the_asks_beside_what_faces_share_on_two_rows --ignored --nocapture \
    | grep '^ASKS' | sed "s/^ASKS/$pass/"
done | tee /dev/stderr | sort -t$'\t' -k2,2 -k3,3g | awk -F'\t' '!seen[$2]++ {
  printf "%s\n  fastest of the passes: %s, %s, %s\n", $2, $3, $4, $5
}'

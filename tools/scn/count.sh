#!/usr/bin/env bash
# count.sh <out dir of build.sh> [row...]: instructions per iteration, by
# callgrind. Each row is run at two iteration counts and differenced, so set-up
# (building the operands, process start) cancels.
set -euo pipefail
bin="$1/target/release/scn"; shift
rows=("$@"); [ ${#rows[@]} -gt 0 ] || rows=(validate extrude union revolve)
one() { RAYON_NUM_THREADS=1 valgrind --tool=callgrind --callgrind-out-file=/dev/null "$bin" "$1" "$2" 2>&1 | awk '/Collected/{print $4}'; }
for r in "${rows[@]}"; do
  lo=$(one "$r" 5); hi=$(one "$r" 25)
  awk -v r="$r" -v l="$lo" -v h="$hi" 'BEGIN{printf "%-10s %12.0f instructions/iteration\n", r, (h-l)/20}'
done

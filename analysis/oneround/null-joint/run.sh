#!/usr/bin/env bash
# PROBE runner: each row writes its own NULLPROBE_DIR under $OUT.
# Usage: run.sh <out-dir> <row>...   rows: pkg@eps  (eps "d" = default)
set -u
OUT=$1; shift
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/home/user/nulljoint-target}
cd "$(dirname "$0")/../../.."
for row in "$@"; do
  pkg=${row%@*}; eps=${row#*@}
  dir=$OUT/$pkg-$eps; mkdir -p "$dir"
  if [ "$eps" = d ]; then unset CAD_TOLERANCE_EPS; else export CAD_TOLERANCE_EPS=$eps; fi
  echo "== $row start $(date +%T)" >> "$OUT/progress"
  NULLPROBE_DIR=$dir cargo nextest run -p "$pkg" --profile ci --no-fail-fast > "$dir/nextest.out" 2>&1
  echo "== $row exit $? $(date +%T) $(grep -E '^ +Summary' "$dir/nextest.out")" >> "$OUT/progress"
done
echo "== ALL DONE $(date +%T)" >> "$OUT/progress"

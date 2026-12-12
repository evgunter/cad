#!/usr/bin/env bash
# Per-decision tallies of one (side, eps, crate) run with the meter applied
# (apply_meter.py), CAD_FUZZ_SEED pinned. Usage:
#   run.sh <checkout> <target-dir> <out-dir> <eps> <crate>
set -u
co=$1; tgt=$2; d=$3; eps=$4; c=$5
rm -rf "$d"; mkdir -p "$d"
( cd "$co" && CT_METER="$d" CAD_TOLERANCE_EPS="$eps" CAD_FUZZ_SEED=0x5eed0c1a11 CARGO_TARGET_DIR="$tgt" \
  cargo nextest run --profile ci -p "$c" --no-fail-fast > "$d.log" 2>&1 )
echo "$d exit=$? files=$(ls "$d" | wc -l)"

#!/usr/bin/env bash
# Runs the ci profile of each crate at the default ε and the least ε (`.config/least-eps`; 1.37e-12 on a tree without it) with the meter applied
# (apply-meter.py) in the checkout $1, its tallies to $2.
# Usage: run-tallies.sh <checkout> <out-dir> [crate...]
set -uo pipefail
tree="$1"; out="$2"; shift 2
crates=("$@"); [ ${#crates[@]} -eq 0 ] && crates=(topo sweep editor-core step-import)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?set a target dir of your own}"
export CARGO_INCREMENTAL=0
export PROPTEST_RNG_SEED="${PROPTEST_RNG_SEED:-20261204}"
export CAD_FUZZ_SEED="${CAD_FUZZ_SEED:-20261204}"
mkdir -p "$out"
cd "$tree"
for eps in 1e-9 "$(cat "$tree/.config/least-eps" 2>/dev/null || echo 1.37e-12)"; do
  for c in "${crates[@]}"; do
    f="$out/$eps-$c.tsv"; rm -f "$f"
    VU_METER="$f" CAD_TOLERANCE_EPS="$eps" \
      cargo nextest run --profile ci -p "$c" --no-fail-fast > "$out/$eps-$c.log" 2>&1
    echo "$eps $c exit=$? lines=$(wc -l < "$f" 2>/dev/null || echo 0)" >> "$out/done.txt"
  done
done
echo finished >> "$out/done.txt"

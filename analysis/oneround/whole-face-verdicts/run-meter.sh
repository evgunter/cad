#!/usr/bin/env bash
# Runs the suites that reach the split's parallelism door with the meter
# patch applied (meter.patch, beside this file), one TSV per (eps, crate).
# Usage: run-meter.sh <out-dir> [crate...]
set -uo pipefail
out="$1"; shift
crates=("$@"); [ ${#crates[@]} -eq 0 ] && crates=(topo sweep editor-core step-import)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?set a target dir of your own}"
for eps in 1e-9 1e-12; do
  for c in "${crates[@]}"; do
    f="$out/$eps-$c.tsv"; rm -f "$f"
    WFV_METER="$f" CAD_TOLERANCE_EPS="$eps" \
      cargo nextest run --profile ci -p "$c" --no-fail-fast > "$out/$eps-$c.log" 2>&1
    echo "$eps $c exit=$? lines=$(wc -l < "$f" 2>/dev/null || echo 0)" >> "$out/done.txt"
  done
done
echo finished >> "$out/done.txt"

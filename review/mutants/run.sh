#!/bin/bash
# Runs each named mutant against geom-brep's curve-pair rows, the suites of
# its integration binary that read pairs, and profile. Writes the failing
# tests of each to $OUT/<mutant>.txt.
set -u
cd "$(dirname "$0")/../.."
OUT=${OUT:?}
FILES="crates/geom-brep/src/curve_pair.rs crates/geom-brep/src/curve_pair/pose.rs crates/geom-brep/src/curve_pair/span.rs"
for m in "$@"; do
  git checkout -- $FILES
  python3 review/mutants/apply.py "$m" || { echo "$m: not applied" > "$OUT/$m.txt"; continue; }
  cargo nextest run --cargo-quiet --profile ci -p geom-brep -p profile -j 2 --no-fail-fast \
    -E 'test(curve_pair) | package(profile) | (binary(all) & test(/box|spans_of|sketch|pair|meet/))' \
    > "$OUT/$m.log" 2>&1
  { grep -E "^\s+(FAIL|SIGABRT|TIMEOUT)" "$OUT/$m.log" | sort -u; grep -E "Summary|error(\[|:)" "$OUT/$m.log" | head -5; } > "$OUT/$m.txt"
  git checkout -- $FILES
done
echo finished

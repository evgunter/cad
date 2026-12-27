#!/bin/bash
# One mutant against the whole of geom-brep's ci suite.
set -u
cd "$(dirname "$0")/../.."
OUT=${OUT:?}
FILES="crates/geom-brep/src/curve_pair.rs crates/geom-brep/src/curve_pair/pose.rs crates/geom-brep/src/curve_pair/span.rs"
m=$1
git checkout -- $FILES
python3 review/mutants/apply.py "$m" || exit 1
cargo nextest run --cargo-quiet --profile ci -p geom-brep -j 2 --no-fail-fast > "$OUT/$m.full.log" 2>&1
{ grep -E "^\s+(FAIL|SIGABRT|TIMEOUT)" "$OUT/$m.full.log" | sort -u; grep -E "Summary|error(\[|:)" "$OUT/$m.full.log" | head -5; } > "$OUT/$m.full.txt"
git checkout -- $FILES

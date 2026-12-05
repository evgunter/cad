#!/usr/bin/env bash
# Claim 4's spot check: topo's boxed-rim containment row with and without Sym's meet override.
set -u
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/review-wall-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only
S=$HOME/.local/share/cad-work/review-wall-roots
T='test(containment_about_a_boxed_rim_answers_as_its_members_do)'
cargo nextest run -p topo -E "$T" --no-capture > $S/claim4-with.txt 2>&1
F=crates/geom-core/src/sym.rs
python3 -I - "$F" <<'PY'
import sys
p = sys.argv[1]
old = """            value: T::meet_readings(first.value, || second().value),
            node: first.node,"""
new = """            value: { let _ = second; first.value },
            node: first.node,"""
s = open(p).read(); assert s.count(old) == 1; open(p, "w").write(s.replace(old, new))
PY
cargo nextest run -p topo -E "$T" --no-capture > $S/claim4-without.txt 2>&1
git checkout -q -- "$F"
echo "=== done"

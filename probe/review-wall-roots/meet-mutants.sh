#!/usr/bin/env bash
# The Sym meet rows under three mutants of Sym::meet_readings, the tree restored after each.
set -u
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/review-wall-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only
F=crates/geom-core/src/sym.rs
OLD='            value: T::meet_readings(first.value, || second().value),
            node: first.node,'
declare -A NEW
# default: first alone
NEW[first-alone]='            value: { let _ = second; first.value },
            node: first.node,'
# second always built
NEW[second-built]='            value: { let s = second(); T::meet_readings(first.value, || s.value) },
            node: first.node,'
# the met value under a fresh opaque node (mints a name)
NEW[opaque-node]='            value: T::meet_readings(first.value, || second().value),
            node: Self::opaque(first.value).node,'
for m in first-alone second-built opaque-node; do
  echo "=== $m"
  python3 -I - "$F" "$OLD" "${NEW[$m]}" <<'PY'
import sys
p, old, new = sys.argv[1:]
s = open(p).read(); assert s.count(old) == 1; open(p, "w").write(s.replace(old, new))
PY
  cargo nextest run -p geom-core --lib --no-fail-fast -E 'test(meet_rows)' 2>&1 | grep -E "^\s+(PASS|FAIL)|Summary|^error" | sed -E 's/\[ *[0-9.]+s\] //' | sort -u
  git checkout -q -- "$F"
done
echo "=== done"

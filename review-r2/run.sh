#!/bin/bash
# run.sh <mutant> <crate> <filter...>: apply, test, list failures, revert.
name=$1; crate=$2; shift 2
cd /home/user/r2m-wt
python3 /home/user/r2-mut/apply.py $name || exit 1
CARGO_TARGET_DIR=/home/user/r2m-target cargo test -j3 -p $crate -- --test-threads 3 "$@" > /home/user/r2-mut/$name.log 2>&1
echo "== $name on $crate: $(grep -c '\.\.\. FAILED' /home/user/r2-mut/$name.log) failed, $(grep -c '\.\.\. ok' /home/user/r2-mut/$name.log) ok"
grep '\.\.\. FAILED' /home/user/r2-mut/$name.log | sed 's/test //; s/ \.\.\. FAILED//' | sort | head -40
grep -E "^error" -A5 /home/user/r2-mut/$name.log | head -12
f=$(python3 - <<PY
import re
src=open('/home/user/r2-mut/apply.py').read()
m=re.search(r"'$name': \('([^']+)'", src)
print(m.group(1))
PY
)
git checkout -q -- $f 2>/dev/null || true

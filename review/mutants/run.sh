#!/usr/bin/env bash
# usage: run.sh <mutant>...   (from the repo root)
S=/tmp/claude-0/s/186654936786/scratchpad
for m in "$@"; do
  git stash -q 2>/dev/null; git stash drop -q 2>/dev/null
  python3 $S/mut/apply.py "$m" || { echo "$m APPLY-FAILED" >> $S/mut/results.txt; continue; }
  git diff > review/mutants/$m.patch
  CARGO_TARGET_DIR=$S/tgt-head CAD_FUZZ_SEED=20261204 RUSTFLAGS="" cargo nextest run -p topo --profile ci --no-fail-fast > $S/logs/mut-$m.log 2>&1
  { echo "== $m"; grep -E "^\s+(FAIL|SIGABRT|TIMEOUT) |Summary|error(\[|:)" $S/logs/mut-$m.log | sed 's/([ 0-9/]*)//' | sort -u | head -40; } >> $S/mut/results.txt
  git checkout -q -- crates
done
echo ALL-DONE >> $S/mut/results.txt

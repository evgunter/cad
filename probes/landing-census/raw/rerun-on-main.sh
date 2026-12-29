#!/bin/bash
# rerun-on-main.sh COMMIT [NAMES]: asks main's own embedding question of every solid each named sweep test finishes, on a checkout of COMMIT.
# NAMES defaults to ../main-same-refusal-names.txt. Needs OUT (a directory for logs) and TREE (a worktree it may overwrite); CARGO_TARGET_DIR is honoured.
set -eu
C=$1; H=$(cd "$(dirname "$0")" && pwd); N=${2:-$H/../main-same-refusal-names.txt}; : "${OUT:?}" "${TREE:?}"
cd "$TREE"; git checkout -qf "$C"; git apply "$H/main-ask-each-finish.patch"
python3 "$H/test-closure.py" "$TREE" sweep "$(cut -d' ' -f2 "$N" | sed 's/::.*//' | sort -u | paste -sd,)"
unset CAD_TOLERANCE_EPS; rm -f "$OUT/ask.tsv"
cargo test --no-run -p sweep --test all > "$OUT/build.log" 2>&1
F=$(sed 's/^[^ ]* /test(=/; s/$/)/' "$N" | paste -sd'|')
CAD_ASK_LOG="$OUT/ask.tsv" cargo nextest run -p sweep --test all --profile ci --ignore-default-filter -E "$F" --no-fail-fast --test-threads "${THREADS:-4}" --tool-config-file "census:$H/../slow-set.nextest.toml" > "$OUT/run.log" 2>&1 || true
python3 "$H/refused-by-test.py" "$OUT" "$N"

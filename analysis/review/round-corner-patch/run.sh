#!/usr/bin/env bash
# run.sh <commit> : builds the probe at a commit of PR 11184 and runs the two witness files.
# Every line of wrong-bodies.txt and wrong-turns.txt should read ERR, and reads OK where a wrong body was built.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(git -C "$here" rev-parse --show-toplevel); w=${WORK:-$repo/../corner-review}
[ -d "$w/tree" ] || git -C "$repo" worktree add -q --detach "$w/tree" "$1"
c=$w/tree/crates/sweep; cp "$here/zz_corner.rs" "$c/tests/"
grep -q zz_corner "$c/Cargo.toml" || printf '\n[[test]]\nname = "zz_corner"\npath = "tests/zz_corner.rs"\n' >> "$c/Cargo.toml"
for f in wrong-bodies wrong-turns; do
  (cd "$c" && SHAPES=$here/$f.txt OUT=$w/$f.out CAD_TOLERANCE_EPS=${EPS:-1e-9} CARGO_PROFILE_TEST_OPT_LEVEL=1 cargo test -q -p sweep --test zz_corner >/dev/null)
  cut -c1-160 "$w/$f.out"
done

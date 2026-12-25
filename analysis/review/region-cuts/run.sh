#!/usr/bin/env bash
# run.sh <commit> [scenes]... : builds the probe at a commit of PR 11213 and holds each volume's bracket to the exact one.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(git -C "$here" rev-parse --show-toplevel); w=${WORK:-$repo/../pads-review}; sha=$1; shift; t=$w/$sha
[ -d "$t" ] || git -C "$repo" worktree add -q --detach "$t" "$sha"
c=$t/crates/sweep; cp "$here/zz_pads.rs" "$c/tests/"
grep -q zz_pads "$c/Cargo.toml" || printf '\n[[test]]\nname = "zz_pads"\npath = "tests/zz_pads.rs"\n' >> "$c/Cargo.toml"
for f in "${@:-q0}"; do
  (cd "$c" && SHAPES=$here/$f.txt OUT=$w/$f.$sha.out CAD_TOLERANCE_EPS=${EPS:-1e-9} CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo test -q -p sweep --test zz_pads >/dev/null)
  echo "## $f"; (cd "$here" && python3 cmpp.py "$f.txt" - "$w/$f.$sha.out")
done

#!/usr/bin/env bash
# run.sh <commit> [scenes]... : builds the probe at a commit of PR 11206 and prints each scene file against its exact volumes.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(git -C "$here" rev-parse --show-toplevel); w=${WORK:-$repo/../ring-review}; sha=$1; shift; t=$w/$sha
[ -d "$t" ] || git -C "$repo" worktree add -q --detach "$t" "$sha"
c=$t/crates/sweep; cp "$here/zz_wall.rs" "$c/tests/"
grep -q zz_wall "$c/Cargo.toml" || printf '\n[[test]]\nname = "zz_wall"\npath = "tests/zz_wall.rs"\n' >> "$c/Cargo.toml"
for f in "${@:-mn}"; do
  (cd "$c" && SHAPES=$here/$f.txt OUT=$w/$f.$sha.out CAD_TOLERANCE_EPS=${EPS:-1e-9} CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo test -q -p sweep --test zz_wall >/dev/null)
  echo "## $f"; if [ "$f" = mn ]; then cut -c1-150 "$w/$f.$sha.out"; else python3 "$here/cmpw.py" "$here/$f.txt" - "$w/$f.$sha.out"; fi
done

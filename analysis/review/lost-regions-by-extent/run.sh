#!/usr/bin/env bash
# run.sh <head> <main> : builds both commits with the probe, sweeps both, and
# prints the comparison with the oracle. Needs git, cargo and python3.
# WORK (default ../../../../cad-review, outside the checkout) holds trees and targets.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(git -C "$here" rev-parse --show-toplevel)
work=${WORK:-$repo/../cad-review}; mkdir -p "$work"; eps=${EPS:-1e-9}
for t in head main; do
  sha=$1; [ $t = main ] && sha=$2
  [ -d "$work/$t" ] || git -C "$repo" worktree add -q --detach "$work/$t" "$sha"
  c=$work/$t/crates/editor-core; cp "$here/zz_probe.rs" "$c/tests/"
  grep -q zz_probe "$c/Cargo.toml" || printf '\n[[test]]\nname = "zz_probe"\npath = "tests/zz_probe.rs"\n' >> "$c/Cargo.toml"
  (cd "$work/$t" && CARGO_TARGET_DIR=$work/$t-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 \
    CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off cargo test -q -p editor-core --test zz_probe --no-run)
done
sweep() { # <name> <cap> [oracle]
  for t in head main; do
    (cd "$work/$t/crates/editor-core" && SHAPES=$work/$1.txt OUT=$work/$1.$t.out CAP=$2 JOBS=$(nproc) CAD_TOLERANCE_EPS=$eps \
      CARGO_TARGET_DIR=$work/$t-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 \
      CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off cargo test -q -p editor-core --test zz_probe >/dev/null)
  done
  echo "### $1 at $eps"; python3 "$here/cmp.py" "$work/$1.main.out" "$work/$1.head.out" ${3:+"$work/$1.oracle"}
}
i=0; for mode in u mix i fl d; do i=$((i+1))
  python3 "$here/gen.py" $((30+i)) ${N:-60} $mode "$work/$mode"; sweep $mode 24 oracle
done
for f in keels line pair curved; do cp "$here/shapes/$f.txt" "$work/"; sweep $f 24; done
for f in merged intersects arena; do cp "$here/shapes/$f".{txt,oracle} "$work/"; sweep $f 120 oracle; done

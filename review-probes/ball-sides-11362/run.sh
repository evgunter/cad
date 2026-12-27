#!/usr/bin/env bash
# run.sh <checkout> <work dir> <from> <to>: build `sides` against the checkout
# and write its lines, sorted, to <work dir>/lines-<from>-<to>.tsv.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tree=$(cd "$1" && pwd); mkdir -p "$2"; work=$(cd "$2" && pwd)
mkdir -p "$work/crate"
sed "s#TREE#$tree#" "$here/Cargo.toml.in" > "$work/crate/Cargo.toml"
rm -rf "$work/crate/src"; cp -r "$here/src" "$work/crate/src"
[ -e "$work/crate/Cargo.lock" ] || cp "$tree/Cargo.lock" "$work/crate/Cargo.lock"
cp "$tree/rust-toolchain.toml" "$work/crate/"
cd "$work/crate"
CARGO_TARGET_DIR="$work/target" cargo build 2>&1 | tail -30
[ "${3:-}" ] || exit 0
"$work/target/debug/sides" "$3" "$4" | sort -n -k1,1 -k2,2 -s > "$work/lines-$3-$4.tsv"
wc -l "$work/lines-$3-$4.tsv"

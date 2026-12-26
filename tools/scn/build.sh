#!/usr/bin/env bash
# build.sh <kernel worktree> <out dir>: builds the scenarios against that tree.
# One out dir per tree; never point two trees at one.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; tree="$(cd "$1" && pwd)"; out="$2"
mkdir -p "$out/src"; out="$(cd "$out" && pwd)"; cp "$here/src/main.rs" "$out/src/main.rs"
sed "s#@TREE@#$tree#" "$here/Cargo.toml.in" > "$out/Cargo.toml"
# the tree's own pins, so both sides of a comparison build what CI builds
cp -n "$tree/Cargo.lock" "$out/Cargo.lock"
cp "$tree/rust-toolchain.toml" "$out/rust-toolchain.toml"
cd "$out" && CARGO_TARGET_DIR="$out/target" cargo build --release

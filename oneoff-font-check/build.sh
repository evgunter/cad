#!/usr/bin/env bash
# One-off. build.sh TARGET_DIR: the two readers, with no path of this machine in them.
set -euo pipefail
cd "$(dirname "$0")"
root=$(pwd -P)
export CARGO_TARGET_DIR=$1
unset RUSTFLAGS CARGO_BUILD_RUSTFLAGS
sep=$'\x1f'
commit=$(rustc -vV | sed -n 's/^commit-hash: //p')
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo${sep}--remap-path-prefix=$root=/readers${sep}--remap-path-prefix=$(rustc --print sysroot)=/sysroot${sep}--remap-path-prefix=$(rustc --print sysroot)/lib/rustlib/src/rust=/rustc/$commit"
export CARGO_INCREMENTAL=0
cargo build --locked --release -q -p font_old -p font_new --target wasm32-unknown-unknown
sha256sum "$1"/wasm32-unknown-unknown/release/font_*.wasm | sed 's, .*/, ,'

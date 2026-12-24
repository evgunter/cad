#!/usr/bin/env bash
# build.sh <checkout> <target dir> <out binary>: the timing program against one checkout's
# editor-core, as an ordinary dependent, so no dev-dependency turns a test feature on.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); tree=$(cd "$1" && pwd); mkdir -p "$2"; target=$(cd "$2" && pwd)
out=$(realpath -m "$3"); w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
cp "$tree/Cargo.lock" "$tree/rust-toolchain.toml" "$w"; cp -r "$here/src" "$w/src"
cat > "$w/Cargo.toml" <<T
[workspace]
[package]
name = "price"
version = "0.0.0"
edition = "2024"
[dependencies]
editor-core = { path = "$tree/crates/editor-core" }
geom-core = { path = "$tree/crates/geom-core" }
[profile.release]
debug-assertions = true
debug = 1
T
cd "$w"
features=$(cargo tree -e features)
if grep -E 'testing|test-support' <<<"$features"; then echo "a test feature is on" >&2; exit 1; fi
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$target" cargo build --release
cp "$target/release/price" "$out"

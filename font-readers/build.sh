#!/usr/bin/env bash
# Builds a font reader to the bytes that name it.
#
#   font-readers/build.sh DIR OUT    the reader in font-readers/DIR, to OUT
#
# The hash holds for the Rust version that DIR/rust-toolchain.toml pins, ON AN
# x86_64-unknown-linux-gnu HOST: the same version on another host names its
# symbols otherwise, and so builds other bytes. Any other host is refused.
set -euo pipefail
export LC_ALL=C
[ $# -eq 2 ] || { sed -n '2,8p' "$0" >&2; exit 2; }
out=$(realpath "$2")
here=$(cd "$(dirname "$0")" && pwd -P)
source=$here/$1
cd "$source"

host=$(rustc -vV | sed -n 's/^host: //p')
commit=$(rustc -vV | sed -n 's/^commit-hash: //p')
[ "$host" = x86_64-unknown-linux-gnu ] || {
  echo "ERROR: this host is $host, and a font reader is built on x86_64-unknown-linux-gnu alone: any other gives other bytes, and so another hash (font-readers/README.md)." >&2
  exit 1
}

target=$(mktemp -d)
trap 'rm -rf "$target"' EXIT

# No path of this machine may reach the file, and no setting of the environment
# or of this repository may change it. Cargo reads the `.cargo/config.toml` of
# every directory above the one that it runs in, so it runs in an empty one. It
# also reads `$CARGO_HOME/config.toml`, which nothing here takes away: a build
# profile set there gives another hash. With the `rust-src` component, rustc writes the local
# paths of std in place of /rustc/<commit>; the third flag puts those back. The
# last flag that matches a path wins.
sysroot=$(rustc --print sysroot)
flags=(
  "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
  "--remap-path-prefix=$here=/font-readers"
  "--remap-path-prefix=$sysroot/lib/rustlib/src/rust=/rustc/$commit"
)
for name in $(env | sed -n 's/^\(CARGO_PROFILE_[A-Z_]*\|CARGO_BUILD_[A-Z_]*\|CARGO_TARGET_[A-Z0-9_]*\|RUSTFLAGS\|RUSTC_WRAPPER\|RUSTC_BOOTSTRAP\)=.*/\1/p'); do
  unset "$name"
done
# Named, since the file that pins it is not above that directory.
RUSTUP_TOOLCHAIN=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
export RUSTUP_TOOLCHAIN
cd "$target"
CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f'; echo "${flags[*]}") \
  cargo build --quiet --manifest-path "$source/Cargo.toml" --locked --release --lib \
  --target wasm32-unknown-unknown --target-dir "$target"
cp "$target/wasm32-unknown-unknown/release/font_reader.wasm" "$out"
sha256sum "$out" | cut -d' ' -f1

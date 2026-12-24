#!/usr/bin/env bash
# Holds the readers that `text-outlines` carries to their sources: each is
# built again and has to come to the bytes that name it, with its licence
# notices beside it, and the newest has to say what its libraries give.
#
#   font-readers/check.sh           what CI runs
#   font-readers/check.sh --write   puts each built reader in place first, to
#                                   publish a new one or to change one that no
#                                   release has carried
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
host=../crates/text-outlines
# Where each source's file belongs. A published reader's row is never changed
# or taken out.
readers=(
  "harfrust-0.16.2 $host/readers"
  "harfrust-0.12.0 $host/tests/readers"
)

built=$(mktemp -d)
trap 'rm -rf "$built"' EXIT
red=0
for row in "${readers[@]}"; do
  read -r source place <<<"$row"
  (cd "$source" && cargo fmt --check && cargo clippy --quiet --locked --all-targets -- -D warnings)
  hash=$(./build.sh "$source" "$built/reader.wasm")
  ./licences.py "$source" >"$built/licences.txt"
  if [ "${1:-}" = --write ]; then
    install -m 644 "$built/reader.wasm" "$place/$hash.wasm"
    install -m 644 "$built/licences.txt" "$place/$hash.licences.txt"
  fi
  if ! cmp -s "$built/reader.wasm" "$place/$hash.wasm"; then
    echo "ERROR: $source builds to $hash, which $place does not hold. A published reader never changes: a new one is a new directory (README.md)."
    red=1
  elif ! cmp -s "$built/licences.txt" "$place/$hash.licences.txt"; then
    echo "ERROR: $place/$hash.licences.txt is not what licences.py says of $source."
    red=1
  else
    echo "$source builds to $hash"
  fi
  echo "$hash" >>"$built/hashes"
done
for file in "$host"/readers/*.wasm "$host"/tests/readers/*.wasm; do
  hash=$(basename "$file" .wasm)
  grep -qx "$hash" "$built/hashes" || { echo "ERROR: no source here builds to $file"; red=1; }
done
[ "$red" = 0 ] || exit 1
cd native-check
cargo fmt --check
cargo clippy --quiet --locked --all-targets -- -D warnings
cargo test --quiet --locked

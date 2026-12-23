#!/usr/bin/env bash
# fmt-check.sh — `cargo fmt --all --check` of the workspace this runs in,
# one package at a time and four packages at once: `--all` hands every
# file to one single-threaded rustfmt. The packages are `--all`'s own:
# every one cargo reads from a path rather than a registry. Exits non-zero
# when any package has a difference.
set -euo pipefail
host=$(rustc -vV | sed -n 's/^host: //p')
cargo metadata --format-version 1 --filter-platform "$host" \
  | jq -r '.packages[] | select(.source == null) | .manifest_path' \
  | xargs -P 4 -I{} cargo fmt --manifest-path {} -- --check

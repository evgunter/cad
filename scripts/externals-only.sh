#!/usr/bin/env bash
# externals-only.sh <cargo command...>: compile a command's external
# dependencies and none of the workspace's own crates.
#
# The cache-priming jobs on main (.github/workflows/ci.yml) save a dependency
# graph and rust-cache drops every workspace member from what it saves, so
# compiling the members costs those jobs most of their time, and the memory
# that got their runners killed, for nothing.
#
# How: RUSTC_WORKSPACE_WRAPPER is this script, which refuses to compile a
# member and lets cargo's queries through. An external never depends on a
# member, so with --keep-going (which the command given must pass) every
# external still builds, under the hash the real build gives it: the wrapper
# reaches only members. The cargo command therefore always fails, and prints
# errors that mean nothing here. This script is red when a crate that is not
# a member failed, or when no member was refused, which means the wrapper did
# not apply and the run proves nothing. A `cargo clippy` sets its own wrapper,
# so prime it with `cargo check`, whose externals are the same.
set -uo pipefail
if [ -n "${EXTERNALS_ONLY_LOG:-}" ]; then
  rustc=$1
  shift
  name=
  prev=
  for arg in "$@"; do
    case $arg in --print | --print=* | -vV) exec "$rustc" "$@" ;; esac
    [ "$prev" != --crate-name ] || name=$arg
    prev=$arg
  done
  echo "$name" >> "$EXTERNALS_ONLY_LOG"
  exit 1
fi
[ $# -gt 0 ] || { echo "usage: externals-only.sh <cargo command...>" >&2; exit 2; }
self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
touch "$work/refused"
EXTERNALS_ONLY_LOG="$work/refused" RUSTC_WORKSPACE_WRAPPER="$self" "$@" 2>&1 | tee "$work/log" \
  | grep -vE '^(error: could not compile|Caused by:|  process didn)' || true
members=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name' | sort -u)
# An external's build script that fails is reported in words of its own.
failed=$(sed -n -e 's/.*could not compile `\([^`]*\)`.*/\1/p' \
  -e 's/.*failed to run custom build command for `\([^ `]*\).*/\1/p' "$work/log" | sort -u)
bad=$(comm -13 <(printf '%s\n' "$members") <(printf '%s\n' "$failed" | sed '/^$/d'))
if [ -n "$bad" ]; then
  echo "externals-only: an external crate did not compile: $(echo "$bad" | xargs)" >&2
  exit 1
fi
if [ ! -s "$work/refused" ]; then
  echo "externals-only: no workspace crate was refused, so the wrapper did not apply" >&2
  exit 1
fi
echo "externals-only: built every external; refused $(sort -u "$work/refused" | wc -l) workspace crates"

#!/bin/bash
# bg.sh worktree targetdir log cargo-args...
cd "$1"; export CARGO_TARGET_DIR="$2" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0; L="$3"; shift 3
cargo test -j 3 "$@" > "$L" 2>&1; echo "EXIT $?" >> "$L"

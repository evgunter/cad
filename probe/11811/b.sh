#!/bin/sh
# Builds the probes; the target directory is the lane's own.
cd "$(dirname "$0")" && CARGO_TARGET_DIR=/home/user/r11811-target CARGO_INCREMENTAL=0 RUST_MIN_STACK=8388608 cargo build -j3 "$@" 2>&1 | grep -A14 '^error\|Finished' | head -80

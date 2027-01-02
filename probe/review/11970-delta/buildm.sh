#!/bin/bash
S=/home/user/rv-11970-scratch; export RUST_MIN_STACK=8388608 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/rv-11970-target
cd $S/head; flock /root/.local/share/cad-work/build.lock cargo build -j3 2>&1 | grep -E "^error|Finished" -A8
cd $S/rows; flock /root/.local/share/cad-work/build.lock cargo test --no-run -j3 2>&1 | grep -E "^error|Finished|Executable" -A8

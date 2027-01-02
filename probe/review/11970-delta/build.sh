#!/bin/bash
S=/home/user/rv-11970-scratch; export RUST_MIN_STACK=8388608 CARGO_INCREMENTAL=0
for w in ${1:-head main}; do T=/home/user/rv-11970-target; [ $w = main ] && T=/home/user/rv-11970-main-target
cd $S/$w; flock /root/.local/share/cad-work/build.lock env CARGO_TARGET_DIR=$T cargo build -j3 2>&1 | grep -v "^ *Compiling\|^warning" | tail -${N:-40}; done

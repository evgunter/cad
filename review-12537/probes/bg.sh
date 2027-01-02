#!/bin/bash
# bg.sh log cargo-args...
cd /root/.local/share/cad-work/review-d; export CARGO_TARGET_DIR=/root/.local/share/cad-work/review-d-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_OPT_LEVEL=1; L="$1"; shift
date +%T > "$L"; cargo test -j 4 "$@" >> "$L" 2>&1; echo "EXIT $?" >> "$L"; date +%T >> "$L"

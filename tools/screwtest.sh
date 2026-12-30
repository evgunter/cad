#!/bin/bash
# screwtest.sh <tree> <target> <out>: sweep's test binary holding the screw suites alone
cd "$1"
cat > crates/sweep/tests/all.rs <<'R'
#[path = "sections_swept_along_a_screw.rs"]
mod sections_swept_along_a_screw;
#[path = "screw_walls_cut_square.rs"]
mod screw_walls_cut_square;
#[path = "screw_walls_turned_and_bored.rs"]
mod screw_walls_turned_and_bored;
R
. /root/work/kshard.env; export CARGO_TARGET_DIR="$2"
cargo test -p sweep --test all --no-run > "$3.log" 2>&1; tail -3 "$3.log"
B=$(sed -n 's/.*tests\/all.rs (\(.*\)).*/\1/p' "$3.log"); cp "$B" "$3" && ls -la "$3"

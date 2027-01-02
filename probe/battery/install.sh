#!/bin/bash
# NEVER MERGE. install.sh TREE SHA: a worktree at /home/user/TREE with the harness in its tests, then its release binary as bin.TREE.
set -e; O=/home/user/swp-out; T=$1; S=$2; cd /home/user/surv-unit; [ -d /home/user/$T ] || git worktree add -q --detach /home/user/$T $S; cd /home/user/$T; git checkout -qf --detach $S
cp $O/bat/h/zz_*.rs crates/editor-core/tests/; for d in $O/bat/h/vis/*.diff; do git apply --3way $d 2>&1 | grep -iE 'conflict|error|does not' || true; done; git reset -q; cp $O/bat/h/all.rs crates/editor-core/tests/all.rs
for f in $(grep -oE 'path = "[^"]+"' crates/editor-core/tests/all.rs | cut -d'"' -f2); do [ -f crates/editor-core/tests/$f ] || echo "GONE $f"; done; grep -rlE '^(<<<<<<<|>>>>>>>)' crates/editor-core/tests || true
[ "$3" = apply ] && { echo "applied $T"; exit 0; }
L=$O/bat/build-$T.log; export CARGO_TARGET_DIR=/home/user/$T-target CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3; : > $L
for i in 1 2 3 4; do flock /tmp/cad-build.lock cargo test --release --no-run -p editor-core --test all >> $L 2>&1 && break; grep -qE '^error\[' $L && break; done
tail -1 $L | grep -q Executable || { echo "BUILD FAILED $T"; grep -E '^error' -A9 $L | head -60; exit 1; }
cp "$(grep -ao "/home/user/$T-target/release/deps/all-[0-9a-f]*" $L | tail -1)" $O/$T.bin; echo $O/$T.bin > $O/bin.$T; echo "BUILT $T $S"

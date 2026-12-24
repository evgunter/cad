#!/bin/bash
# sweepmut.sh <mutant|none> [eps6]: apply, build sweep tests, run the PR's cone rows and the r2 probes, revert.
name=$1
cd /home/user/r2m-wt
if [ "$name" != none ]; then python3 /home/user/r2-mut/apply.py $name || exit 1; fi
CARGO_TARGET_DIR=/home/user/r2m-target cargo test -j3 -p sweep --test all --no-run > /home/user/r2-mut/$name.sweep.build.log 2>&1
BIN=$(grep -o "/home/user/r2m-target/debug/deps/all-[0-9a-f]*" /home/user/r2-mut/$name.sweep.build.log | tail -1)
cd /home/user/r2m-wt/crates/sweep
timeout 1500 $BIN cone_join_lane:: cone_operand_rows:: operand_gate_pose:: verbs_germarms:: r2_probe_boolean:: --test-threads 3 > /home/user/r2-mut/$name.sweep.log 2>&1
echo "== $name on sweep (default eps): $(grep -c '\.\.\. FAILED' /home/user/r2-mut/$name.sweep.log) failed, $(grep -c '\.\.\. ok' /home/user/r2-mut/$name.sweep.log) ok, exit $?"
grep '\.\.\. FAILED' /home/user/r2-mut/$name.sweep.log | sed 's/test //; s/ \.\.\. FAILED//' | sort
if [ "$2" = eps6 ]; then
  CAD_TOLERANCE_EPS=1e-6 timeout 1200 $BIN operand_gate_pose::a_bar_through_the_cone_wall_builds_at_every_pose --test-threads 1 > /home/user/r2-mut/$name.sweep6.log 2>&1
  echo "== $name on sweep (1e-6, the bar row): $(grep -c '\.\.\. FAILED' /home/user/r2-mut/$name.sweep6.log) failed, $(grep -c '\.\.\. ok' /home/user/r2-mut/$name.sweep6.log) ok"
  grep "panicked" -A2 /home/user/r2-mut/$name.sweep6.log | cut -c1-300 | head -6
fi
cd /home/user/r2m-wt
git checkout -q -- crates/geom crates/geom-brep crates/topo

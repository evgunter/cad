#!/usr/bin/env bash
# Review R1 battery: HEAD rows + probes, mutants, base fan-mev row.
set -u
W=/root/.local/share/cad-work/topo-rv8925-R1
cd $W/cad
export CARGO_TARGET_DIR=/home/user/topo-rv8925-R1-target
ROWS='test(/one_record|glued_pair_rows|a_class_across_members|a_glued_class_is_read_whole|a_verdict_moves_only|merge_faces/)'
echo "== HEAD $(date)"
cargo nextest run -p topo --no-fail-fast -E "$ROWS" > $W/out-head-rows.log 2>&1; echo "head rows exit $?"
cargo nextest run -p topo --no-fail-fast --run-ignored only --no-capture -E 'test(/review_8925_r1_probes|member_order_probe/)' > $W/out-head-probes.log 2>&1; echo "head probes exit $?"
for m in M2 M3 M4 M5 M6; do
  echo "== $m $(date)"
  python3 $W/mut/mut.py $m
  cargo nextest run -p topo --no-fail-fast -E "$ROWS" > $W/out-$m-rows.log 2>&1; echo "$m rows exit $?"
  if [ $m = M5 ] || [ $m = M4 ]; then
    cargo nextest run -p topo --no-fail-fast --run-ignored only --no-capture -E 'test(/review_8925_r1_probes::r1_claim5|review_8925_r1_probes::r1_claim2_the_kept/)' > $W/out-$m-probes.log 2>&1; echo "$m probes exit $?"
  fi
  git checkout -q -- crates/topo/src
done
echo "== BASE $(date)"
if [ ! -d $W/base ]; then git worktree add -q --detach $W/base f9078dc6225fd16ff25b6e3404bcedb691660f54; fi
cd $W/base
cargo nextest run -p topo --lib --no-fail-fast -E 'test(=euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it)' > $W/out-base-fanmev.log 2>&1; echo "base fanmev exit $?"
echo "== DONE $(date)"

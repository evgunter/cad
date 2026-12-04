#!/bin/bash
# Attribution: three ruling tests' Embedded asks (census door) and the closed-conic slow row, at main commits.
cd /home/user/soa-base
export CARGO_TARGET_DIR=/home/user/soa-maintarget
OUT=/home/user/soa-attr
mkdir -p $OUT
G='test(=parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings) | test(=a_ruling_through_a_box_corner_edge::a_wall_through_a_box_edge_builds_every_op_but_the_ring) | test(=parallel_cylinder_join::rods_across_the_wall_join_along_their_rulings)'
S='test(=a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent)'
for c in "$@"; do
  git checkout -q -f $c && git clean -qfd crates
  if git apply --3way /tmp/claude-0/soa/gate.patch 2>$OUT/$c.apply; then gate=1; else gate=0; fi
  echo "== $c gate=$gate $(date +%T)" >> $OUT/progress
  cargo nextest run -j 3 --build-jobs 6 -p sweep --test all -E "$S" > $OUT/$c.slow 2>&1
  echo "   slow done $(date +%T)" >> $OUT/progress
  if [ $gate = 1 ]; then TMP_GATE=1 cargo nextest run -j 3 --build-jobs 6 -p sweep --test all --no-capture -E "$G" > $OUT/$c.gate 2>&1; fi
  echo "   gate done $(date +%T)" >> $OUT/progress
  git checkout -q -f .
done
echo ALLDONE >> $OUT/progress

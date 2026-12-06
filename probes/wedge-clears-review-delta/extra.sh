#!/bin/bash
# usage: extra.sh <tag> : the three main-red rows (messages), and the two slow valid rows alone
W=~/.local/share/cad-work/wedge-clears-review; D=$W/delta
source $W/env.sh; cd /home/user/cad; unset CAD_TOLERANCE_EPS
S=self_intersection_proves_injectivity
echo "=== three rows"
cargo nextest run --profile ci --ignore-default-filter -p sweep --no-fail-fast -j 3 --failure-output final --success-output final \
  -E "test(=$S::a_four_arc_barrel_holds_at_both_scalars_in_every_pose) | test(=$S::the_rounded_octagon_holds_at_both_scalars_in_every_pose) | test(=$S::a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints)" 2>&1
echo "=== alone"
for t in $S::every_drum_of_the_ring_family_holds_in_every_pose $S::a_two_arc_lunes_hollow_holds_turned_six_ways; do
  cargo nextest run --profile ci --ignore-default-filter -p sweep -j 1 --success-output final -E "test(=$t)" 2>&1 > $D/.alone.tmp; grep -E "^\s+(PASS|FAIL)" $D/.alone.tmp | head -1; grep -o "splits: [0-9]*" $D/.alone.tmp | awk '{s+=$2} END{print "  summed splits", s}'
done
echo done-extra

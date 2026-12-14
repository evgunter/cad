#!/bin/bash
# usage: mut.sh <name>... : apply, build, run the row set, restore
W=~/.local/share/cad-work/wedge-clears-review; D=$W/d2
source $W/env.sh; cd /home/user/cad; unset CAD_TOLERANCE_EPS
SRC="crates/topo/src/clearance.rs crates/topo/src/injective.rs"
S=self_intersection_proves_injectivity
F="test(/tongue_rows::at_(f64|interval)::rows::(d2_probe_a_shallow|a_face_through|a_dip_through|a_dip_no_deeper|the_clear|the_far_corner_a_band|the_control_tongue)/) | test(/revolved_notch_bodies::.*the_revolved_notch_is_embedded/) | test(a_sector_sliver_two_bands_deep) | test(the_strip_drops_no_point) | test(the_mitre_folded_back) | test(the_corners_bodies_read_their_thin_faces_middles) | test(=$S::a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds) | test(=$S::a_base_tipped_through_a_cut_cones_wall_never_reads_embedded) | test(/$S::a_flap_through/) | test(=$S::the_carvetail_fold_is_refused_at_its_seam_and_never_holds) | test(=$S::a_revolved_ball_holds_only_after_it_splits) | test(=$S::a_cone_holds)"
for name in "$@"; do
  git checkout -q $SRC
  L=$D/mut-$name.log; : > $L
  [ $name = head ] || python3 $D/patch.py $name >> $L 2>&1 || { echo "PATCH FAILED" >> $L; continue; }
  git diff -- $SRC > $D/mut-$name.diff
  cargo nextest run --no-run --profile ci -p topo -p sweep >> $L 2>&1 || { echo "BUILD FAILED" >> $L; continue; }
  cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep --no-fail-fast -j 3 --failure-output immediate --success-output immediate -E "$F" >> $L 2>&1
  echo done-mutant >> $L
done
git checkout -q $SRC
echo done > $D/mut.done

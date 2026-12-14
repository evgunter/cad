#!/bin/bash
W=~/.local/share/cad-work/wedge-clears-review; D=$W/d2
source $W/env.sh; cd /home/user/cad; unset CAD_TOLERANCE_EPS
SRC="crates/topo/src/clearance.rs crates/topo/src/injective.rs"
S=self_intersection_proves_injectivity
alone(){ # tag, tests...
  tag=$1; shift
  for t in "$@"; do cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep -j 1 -E "test(=$t)" 2>&1 | grep -E "^\s+(PASS|FAIL)" | head -1 | sed "s/^/$tag /"; done
}
three(){ cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep --no-fail-fast -j 3 --failure-output immediate -E "test(=$S::a_four_arc_barrel_holds_at_both_scalars_in_every_pose) | test(=$S::the_rounded_octagon_holds_at_both_scalars_in_every_pose) | test(=$S::a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints)" 2>&1; }
TIMED="$S::every_drum_of_the_ring_family_holds_in_every_pose a_seamless_pipe_cut_by_an_oblique_plane_measures::the_mitre_folded_back_through_the_wall_is_told_it_crosses $S::a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds tongue_rows::at_f64::rows::a_face_through_its_neighbours_inside_is_told_it_crosses tongue_rows::at_interval::rows::a_face_through_its_neighbours_inside_is_told_it_crosses"
# 1. head
git checkout -q $SRC
cargo nextest run --no-run --profile ci -p topo -p sweep > $D/build-head2.log 2>&1
for eps in 1e-6 1e-12; do
  echo "=== eps $eps"; CAD_TOLERANCE_EPS=$eps cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep --no-fail-fast -j 3 --failure-output immediate -E "test(/tongue_rows::at_(f64|interval)::rows::(a_face_through|a_dip_through|the_far_corner_a_band|the_clear)/) | test(a_sector_sliver_two_bands_deep) | test(=$S::the_carvetail_fold_is_refused_at_its_seam_and_never_holds)" 2>&1 | grep -E "^\s+(PASS|FAIL)|Summary"
done > $D/eps-head.log 2>&1
three > $D/three-head.log 2>&1
alone head $TIMED > $D/alone-head.log 2>&1
alone head $TIMED >> $D/alone-head.log 2>&1
cargo nextest list --profile ci --ignore-default-filter -p topo -p sweep --message-format json 2>/dev/null | python3 scripts/check-slow-set-names.py > $D/names.log 2>&1; echo "names-rc-$?" >> $D/names.log
cargo nextest run --profile ci -p geom-core --run-ignored all --ignore-default-filter -E "test(/certified_endpoint_census/)" > $D/census.log 2>&1; echo "census-rc-$?" >> $D/census.log
# 2. two more mutants
$D/mut.sh b2 y2
rm -f $D/mut.done
# 3. base behaviour
python3 $D/patch.py BASE
cargo nextest run --no-run --profile ci -p topo -p sweep > $D/build-base.log 2>&1
three > $D/three-base.log 2>&1
alone base $TIMED > $D/alone-base.log 2>&1
alone base $TIMED >> $D/alone-base.log 2>&1
# 4. tours at release: base behaviour, then head
unset RUSTC_WORKSPACE_WRAPPER CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG CARGO_PROFILE_TEST_STRIP CARGO_PROFILE_DEV_OPT_LEVEL CARGO_PROFILE_TEST_OPT_LEVEL CARGO_PROFILE_DEV_LTO CARGO_PROFILE_TEST_LTO
(cd demos/tour && cargo run --release --example embed_walk 2> $D/tour-base.err | grep '^WALK' > $D/tour-base.txt)
git checkout -q $SRC
(cd demos/tour && cargo run --release --example embed_walk 2> $D/tour-head.err | grep '^WALK' > $D/tour-head.txt)
echo done > $D/chain2.done

#!/bin/bash
set -u
S=/tmp/claude-0/s/356086018197/scratchpad
export CARGO_TARGET_DIR=$S/gtarget CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 TMP_TRACE=1
T='test(=contact9_side_codes::the_splitting_twin_reads_the_dipping_edge_at_its_far_vertex)|test(=contact9_side_codes::a_near_coincident_pair_at_a_corner_refuses_typed)|test(=contact9_side_codes::a_sector_parallel_at_a_short_arm_is_coplanar_only_if_its_bounds_read_on)|test(=sliver_shell_role::a_needle_reads_every_pair_of_its_cells_definite)|test(=sliver_shell_role::a_wedge_beside_a_lump_is_a_solid_of_its_own)|test(=contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex)|test(=contact9_side_codes::a_vertex_pair_reads_a_dipping_chord_at_its_far_vertex)|test(/^contact9_side_codes::/)|test(/^sliver_shell_role::/)'
for side in base arm; do
  cd $S/gwt && git checkout -q -f rvA-gate-$side
  date -u +"%H:%M start $side" >> $S/gate.progress
  cargo nextest run -p topo --test all --no-fail-fast --no-capture -E "$T" > $S/gate-$side.build 2>&1
  echo "EXIT $?" >> $S/gate-$side.build
  date -u +"%H:%M done $side" >> $S/gate.progress
done
echo ALLDONE >> $S/gate.progress

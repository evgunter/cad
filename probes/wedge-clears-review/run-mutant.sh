#!/bin/bash
# usage: mutant.sh <name> <topo|both> [extra topo filter]
# Assumes the mutation is applied in the tree. Builds, runs the row sets, writes $W/mut-<name>.log
W=~/.local/share/cad-work/wedge-clears-review
source $W/env.sh
cd /home/user/cad
name=$1; scope=$2; extra=$3
log=$W/mut-$name.log
: > $log
TOPO_F='test(a_sector_sliver_two_bands_deep) | test(probe_the_sector_sliver) | test(/tongue_rows::at_(f64|interval)::rows::the_/) | test(the_strip_drops_no_point) | test(the_mitre_folded_back) | test(probe_a_face_through) | test(probe_a_far_corner) | test(probe_a_plane_wedge) | test(the_sector_slivers_meet_is_certified)'
[ -n "$extra" ] && TOPO_F="$TOPO_F | $extra"
SWEEP_F='test(the_carvetail_fold) | test(a_flat_cone_on_its_base) | test(a_seam_crossing_cylinder_pierced) | test(a_base_tipped_through) | test(/a_flap_through/)'
pk="-p topo"; [ $scope = both ] && pk="-p topo -p sweep"
echo "=== build" >> $log
cargo nextest run --no-run --profile ci $pk >> $log 2>&1 || { echo "BUILD FAILED" >> $log; echo done-mutant >> $log; exit 1; }
echo "=== topo rows" >> $log
cargo nextest run --profile ci --ignore-default-filter -p topo --no-fail-fast -j 3 --failure-output final --success-output final -E "$TOPO_F" >> $log 2>&1
if [ $scope = both ]; then
  echo "=== sweep rows" >> $log
  cargo nextest run --profile ci --ignore-default-filter -p sweep --no-fail-fast -j 3 --failure-output final --success-output final -E "$SWEEP_F" >> $log 2>&1
fi
echo done-mutant >> $log

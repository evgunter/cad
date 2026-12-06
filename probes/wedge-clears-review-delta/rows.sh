#!/bin/bash
# usage: rows.sh <tag> <eps...> ; the unit's rows + delta probes on the tree as it stands (already built)
W=~/.local/share/cad-work/wedge-clears-review; D=$W/delta
source $W/env.sh; cd /home/user/cad
tag=$1; shift
S=self_intersection_proves_injectivity
for eps in "$@"; do
  if [ $eps = default ]; then unset CAD_TOLERANCE_EPS; else export CAD_TOLERANCE_EPS=$eps; fi
  echo "=== eps $eps"
  cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep --no-fail-fast -j 3 --failure-output final --success-output final \
    -E "test(/tongue_rows::/) | test(a_sector_sliver_two_bands_deep) | test(the_strip_drops_no_point) | test(the_mitre_folded_back) | test(=$S::the_carvetail_fold_is_refused_at_its_seam_and_never_holds) | test(=$S::a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds) | test(=$S::a_flat_cone_on_its_base_is_never_told_it_crosses) | test(=$S::a_base_tipped_through_a_cut_cones_wall_never_reads_embedded) | test(/$S::a_flap_through/)" 2>&1
done
echo done-rows

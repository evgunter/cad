#!/bin/bash
cd /home/user/cad
. /root/.local/share/cad-work/near-run-review/env.sh
O=/root/.local/share/cad-work/near-run-review/out; mkdir -p $O/mut
P="-p topo -p geom -p geom-brep -p geom-core -p sweep"
timeout 1500 cargo nextest run $P --profile ci --ignore-default-filter --no-capture -j 1 -E 'package(topo) & test(/review_probe_thin_caps/)' > $O/caps.log 2>&1
FAST='(package(topo) & test(/part_distance::rows::(each|a_lemon|every)|near_run::rows::what|near_run_bodies::at_(f64|interval)::rows::(a_face_wholly|a_cone_face|a_face_in_the_band|a_part_a_band|a_root_edge|the_controls)|cap_rows::a_|the_fin_crown_is_embedded_at_the_gates_budgets|revolved_notch_bodies::at_f64::rows::(the_revolved_notch_is_embedded|the_turned_notch)/)) | (package(sweep) & test(/the_carvetail_fold_reads_violated|a_closed_spine_reads_violated|the_carvetail_loft_reads_violated|a_flap_through_a_run_at_its_vertex|a_flap_through_a_reflex_face|a_flap_through_the_mirrored_rings|a_lens_of_two_spheres_holds|two_bricks_a_band_apart/))'
for m in none noasks notrim nohigh band2 bandhalf bandeps alloff cone_one cone_swap mv_noderiv mv_gradmid heldrop atonce partunread oldcount undecided_station onestation reachinf nolband whole_inv whole_skip ownends outside_kept undecided_dropped floor2x oneside budgetnone; do
  NR_MUT=$m timeout 900 cargo nextest run $P --profile ci --no-fail-fast --ignore-default-filter -j 4 -E "$FAST" > $O/mut/A_$m.log 2>&1
  echo "$m: $(grep -E '^\s+(FAIL|SIGTERM|TIMEOUT|SIGABRT)' $O/mut/A_$m.log | awk '{print $NF}' | sort -u | tr '\n' ' ') | $(grep Summary $O/mut/A_$m.log | cut -c1-90)" >> $O/mut/A_summary.txt
done
echo ALLDONE >> $O/mut/A_summary.txt

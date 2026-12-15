#!/bin/bash
cd /home/user/cad
. /root/.local/share/cad-work/near-run-review/env.sh
O=/root/.local/share/cad-work/near-run-review/d/mut; mkdir -p $O
P="-p topo -p geom -p geom-brep -p geom-core -p sweep"
A='(package(topo) & test(/near_run_bodies::|revolved_notch_bodies::.*(embedded_across|turned_notch)|part_distance::|near_run::rows|the_fin_crown|narrow_faces_rows/) - test(/review_probe|a_wall_whose_foot|two_four_and_eight|a_part_within_the_band|a_notched_tongue|every_poked/)) | (package(sweep) & test(/self_intersection_proves_injectivity::(the_carvetail|a_closed_spine|a_copy_pushed|two_filleted|a_flap_through|a_lens_of_two_spheres|two_bricks_a_band)/))'
B='package(topo) & test(/near_run_bodies::at_f64::rows::(a_wall_whose_foot|two_four|the_verdicts|a_part_within_the_band|a_notched_tongue)|every_poked/)'
run() { # name envs filter tag
  env $2 timeout 240 cargo nextest run $P --profile ci --no-fail-fast --ignore-default-filter -j 4 -E "$3" > $O/$4_$1.log 2>&1
  echo "$4 $1: $(grep -E '^\s+(FAIL|SIGTERM|TIMEOUT|SIGABRT|SIGSEGV)' $O/$4_$1.log | awk '{print $NF}' | sed 's/.*:://' | sort -u | tr '\n' ' ') | $(grep Summary $O/$4_$1.log | sed 's/.*tests run: //; s/, [0-9]* skipped//')" >> $O/summary.txt
}
for m in m3 m4 m5 m6 m6b m7 m8 m9 m10 m11 m12 m13 m14 m15 m16 m17 m18 m19 m20 m21 inf_not_past witness_any order_rev halve_param noprune floor2x; do
  run $m "NR_MUT=$m" "$A" A
done
run force_budget "NR_FORCE_BUDGET=1 NR_MUT=none" "$A" A
run force_budget_m21 "NR_FORCE_BUDGET=1 NR_MUT=m21" "$A" A
CAD_TOLERANCE_EPS=1e-6 run m13_1e-6 "NR_MUT=m13" 'package(topo) & test(/cap_rows::a_/)' A
CAD_TOLERANCE_EPS=1e-6 run none_1e-6 "NR_MUT=none" 'package(topo) & test(/cap_rows::a_/)' A
echo TIER_A_DONE >> $O/summary.txt
for m in none m4 m5 m6 m6b m14 m21 order_rev noprune; do
  env NR_MUT=$m timeout 420 true; run $m "NR_MUT=$m" "$B" B
done
echo ALLDONE >> $O/summary.txt

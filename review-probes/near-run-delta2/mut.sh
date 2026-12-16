#!/bin/bash
cd /home/user/cad
. /root/.local/share/cad-work/near-run-review/env.sh
O=/root/.local/share/cad-work/near-run-review/d2/mut; mkdir -p $O
P="-p topo -p geom -p geom-brep -p geom-core -p sweep"
A='(package(topo) & test(/near_run_bodies::|revolved_notch_bodies::.*(embedded_across|turned_notch|a_proved_crossing)|part_distance::|near_run::rows|the_fin_crown|narrow_faces_rows|tongue_rows::.*the_clear_tongues/) - test(/review_probe|cap_scan_causes|the_cap_scan_clears|a_wall_whose_foot|two_four_and_eight|a_part_within_the_band|a_notched_tongue|every_poked/)) | (package(sweep) & test(/self_intersection_proves_injectivity::(the_carvetail|a_closed_spine|a_flap_through|a_lens_of_two_spheres|two_bricks_a_band)/))'
for m in none on_forced reachinf budget_not_held m5 m7 m12 m14 m16 m18 foot_unchecked foot_low inband_no_w no_toward noasks; do
  NR_MUT=$m timeout 200 cargo nextest run $P --profile ci --no-fail-fast --ignore-default-filter -j 2 -E "$A" > $O/$m.log 2>&1
  echo "$m: $(grep -E '^\s+(FAIL|SIGTERM|TIMEOUT|SIGABRT)' $O/$m.log | awk '{print $NF}' | sed 's/.*:://' | sort -u | tr '\n' ' ') | $(grep Summary $O/$m.log | sed 's/.*tests run: //; s/, [0-9]* skipped//')" >> $O/summary.txt
done
echo ALLDONE >> $O/summary.txt

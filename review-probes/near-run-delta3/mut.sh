#!/bin/bash
cd /home/user/cad
. /root/.local/share/cad-work/near-run-review/env.sh
O=/root/.local/share/cad-work/near-run-review/d4/mut; mkdir -p $O
P="-p topo -p geom -p geom-brep -p geom-core -p sweep"
A='package(topo) & test(/part_distance::rows|cap_rows|a_proved_crossing|a_refusal_the_asks_hold|near_run_bodies::at_f64|narrow_faces_rows|share_nothing_rows|the_turned_notch/) - test(/the_cap_scan_clears|a_wall_whose_foot|two_four|a_part_within_the_band|a_notched_tongue|a_slit_ring_is_refused/)'
for m in none none2 m12a m12b m13 m16 m27 m25 m26 bandgap_never bracketbudget_never; do
  NR_MUT=$m timeout 400 cargo nextest run $P --profile ci --no-fail-fast --ignore-default-filter -j 2 -E "$A" > $O/$m.log 2>&1
  echo "$m: $(grep -E '^\s+(FAIL|SIGTERM|TIMEOUT|SIGABRT)' $O/$m.log | awk '{print $NF}' | sed 's/.*:://' | sort -u | tr '\n' ' ') | $(grep Summary $O/$m.log | sed 's/.*tests run: //; s/, [0-9]* skipped//; s/Summary//')" >> $O/summary.txt
done
echo ALLDONE >> $O/summary.txt

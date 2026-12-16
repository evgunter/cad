#!/bin/bash
cd /home/user/cad
. /root/.local/share/cad-work/near-run-review/env.sh
D=/root/.local/share/cad-work/near-run-review/d2
P="-p topo -p geom -p geom-brep -p geom-core -p sweep"
for e in 1e-9 1e-12 1e-6; do
  CAD_TOLERANCE_EPS=$e NR_BUDGETS=4096,1024 NR_FRAMES=20 timeout 900 cargo nextest run $P --profile ci --ignore-default-filter --no-capture -j 1 -E 'package(topo) & test(/review_probe_cap_scan_2/)' > $D/scan_$e.log 2>&1
done
echo ALLDONE > $D/scan.done

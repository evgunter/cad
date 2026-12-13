#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1
cd $W/base
REVIEW_OUT=$W/out_base cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(review_table_a_base)' > $W/out_base/table.log 2>&1
$W/run_seeds.sh $W/base $W/out/seeds_base.txt
cd /home/user/cad
CAD_TOLERANCE_EPS=1e-6 REVIEW_OUT=$W/out_eps6 cargo nextest run -p geom -p geom-brep -p topo --profile ci > $W/out/eps6_head.log 2>&1
echo "exit $?" >> $W/out/eps6_head.log

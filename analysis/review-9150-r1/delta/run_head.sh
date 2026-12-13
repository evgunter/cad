#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1
cd /home/user/cad
REVIEW_OUT=$W/out cargo nextest run -p geom --profile ci --ignore-default-filter -E 'test(review_dump) | test(review_skew)' > $W/out/geom.log 2>&1; echo "exit $?" >> $W/out/geom.log
REVIEW_OUT=$W/out_head cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(review_doors) | test(review_near_gap)' > $W/out_head/run.log 2>&1; echo "exit $?" >> $W/out_head/run.log

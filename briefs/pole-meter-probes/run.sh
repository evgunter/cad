#!/bin/bash
# run.sh <name> <eps>  -- runs <name>.spec through head and base at eps
name=$1; eps=$2; d=/home/user/review-scratch/battery
for side in head base; do
  if [ $side = head ]; then w=/home/user/cad; t=/home/user/review-target; else w=/home/user/review-base; t=/home/user/review-target-base; fi
  (cd $w && REVIEW_BODIES=$d/$name.spec REVIEW_OUT=$d/$name.$side CAD_TOLERANCE_EPS=$eps CARGO_TARGET_DIR=$t cargo nextest run --profile ci -p geom-brep -E 'test(zz_review_battery)' 2>&1 | grep -E "Summary|FAIL|error" )
done

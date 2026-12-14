#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1/d3
cd /home/user/cad
REVIEW_RATIOS=0.3,1.0 REVIEW_OUT=$W/out cargo nextest run -p geom --profile ci --ignore-default-filter -E 'test(review_dump) | test(review_skew)' > $W/out/geom.log 2>&1; echo "exit $?" >> $W/out/geom.log
REVIEW_OUT=$W/out_head cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(review_doors) | test(an_ellipses_form_stays_within_its_bound_on_every_chart) | test(review_parabola_pose) | test(review_exact_sin_cos) | test(a_cone_sections_form_stays_within_its_bound)' > $W/out_head/run.log 2>&1; echo "exit $?" >> $W/out_head/run.log

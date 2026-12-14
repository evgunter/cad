#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1/d2
cd /home/user/cad
REVIEW_OUT=$W/out cargo nextest run -p geom --profile ci --ignore-default-filter -E 'test(review_dump)' > $W/out/geom.log 2>&1; echo "exit $?" >> $W/out/geom.log
REVIEW_OUT=$W/out_head cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(review_doors) | test(an_ellipses_form_stays_within_its_bound_on_every_chart) | test(an_arc_held_round_ellipses_roots_land_at_the_truths)' > $W/out_head/run.log 2>&1; echo "exit $?" >> $W/out_head/run.log

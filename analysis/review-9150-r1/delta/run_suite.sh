#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1
cd /home/user/cad
CAD_TOLERANCE_EPS=1e-12 REVIEW_OUT=$W/out_half cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(an_in_band_cone_section_certifies_through_the_projected_lane) | test(a_needle_cones_far_section) | test(a_round_ellipse_grazing)' > $W/out/c8.log 2>&1; echo "exit $?" >> $W/out/c8.log
REVIEW_OUT=$W/out_half cargo nextest run -p geom -p geom-brep -p topo --profile ci > $W/out/suite.log 2>&1; echo "exit $?" >> $W/out/suite.log

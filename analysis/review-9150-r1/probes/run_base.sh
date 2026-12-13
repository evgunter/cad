#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1
cd $W/base
REVIEW_OUT=$W/out_base cargo nextest run -p geom --profile ci --ignore-default-filter -E 'test(review_height_bits)' > $W/out_base/height.log 2>&1
echo "exit $?" >> $W/out_base/height.log
REVIEW_OUT=$W/out_base cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(review_doors) | test(review_near_gap) | test(review_table_a_base) | test(a_window_reading_the_dense_distance_contradicts_is_pinned_red)' > $W/out_base/run.log 2>&1
echo "exit $?" >> $W/out_base/run.log

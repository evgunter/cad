#!/bin/bash
# usage: run.sh <mutant> ; runs the focused set under REVIEW_MUT
cd /home/user/cad
M=$1
OUT=/tmp/claude-0/s/807735663444/scratchpad/mut-$M.log
export REVIEW_MUT=$M
{
cargo nextest run -p topo --lib --no-fail-fast -E 'test(second_order_rows) | test(the_class_decides_which_separators_run) | test(margin_reach_rows)' 2>&1 | grep -E "FAIL \[|Summary|panicked" 
cargo nextest run -p sweep --test all --no-fail-fast --run-ignored all -E 'test(/^wedge_end_doors::/) | test(=self_intersection_proves_injectivity::a_declared_wedge_0_kiss_holds_by_the_second_order_arm) | test(/^a_tied_vertex_is_kept_as_a_fact::/) | test(/^split_across_a_revolve_seam::a_plane_touching/) | test(/^tang_circle_cylinder::/)' 2>&1 | grep -E "FAIL \[|TIMEOUT|Summary|panicked|^\s+\S.*:(both|as built|turned|mirrored)" 
} > $OUT
echo DONE >> $OUT

cd /root/.local/share/cad-work/review-12209-scratch
R="a_loop_longer_than_a_ball_about_its_edge_shells an_edge_round_a_long_loops_tip_shells a_hole_at_a_degree_shells a_mouth_that_goes_alone_refuses a_hole_that_breaks_out_of_the_side_refuses a_floor_through_the_cavitys_far_wall_shells_silently"
for m in BALL=none BALL=0.4 BALL=0.64 BALL=10; do
 for r in $R; do timeout 900 env RV_$m ./rows-mut shell_pipe_tee::$r --exact > rm.tmp 2>&1; rc=$?; echo "$m $r rc=$rc $(grep -a "panicked" -A2 rm.tmp | tr '\n' ' ' | cut -c1-260)"; done
done
echo ENDROWS

S=/tmp/claude-0/s/048966761900/scratchpad
cd ~/.local/share/cad-work/review-d/crates/sweep
g(){ a=$(RA_FAULT=$1 CAD_TOLERANCE_EPS=1e-6 timeout 900 $S/rdc --test-threads 4 "${@:2}" 2>&1 | grep "FAILED\|test result"); echo "== $1 ${@:2}: $a" | cut -c1-700; }

P=a_ball_and_a_ring_cross_a_leaned_post
time g 0 a_frustum_combines_with_a_leaned_post a_ball_combines_with_a_leaned_post
g 24 a_frustum_combines_with_a_leaned_post a_ball_combines_with_a_leaned_post
g 20 a_frustum_combines_with_a_leaned_post &
g 22 a_frustum_combines_with_a_leaned_post &
g 21 a_ball_combines_with_a_leaned_post &
wait
echo DONE

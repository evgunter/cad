#!/bin/bash
# mu.sh N : unit tests under mutant N
cd /home/user/rv-head/crates/step-import
o=$(RVM=$1 timeout 100 ~/bin/unitm --test-threads 1 build::tests::an_edge_on_a_spline build::tests::a_split_hole build::tests::a_curve_near build::tests::a_curve_beside build::tests::a_vertex_ build::tests::a_root_at geometry:: 2>&1)
echo "M$1: $(echo "$o" | grep -E '^test .*FAILED' | sed 's/test //;s/ \.\.\. FAILED//' | tr '\n' ' ') | $(echo "$o" | grep 'test result' | cut -c1-50)"

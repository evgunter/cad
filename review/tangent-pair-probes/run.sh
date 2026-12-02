cd /home/user/cad
for m in chord negheading nodir always aminusb length tiltheading tilt; do
  cp /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/probe_injective.rs crates/topo/src/injective.rs
  python3 /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/mut/mutate.py $m || { echo "MUTATE FAIL $m"; continue; }
  echo "=== $m" 
  cargo nextest run -p topo --lib --no-fail-fast -E 'test(review_probe_graph_run) | test(the_runs_other_edge_is_read) | test(the_graph_runs_on_along) | test(the_bisector_parts) | test(a_side_grazing) | test(two_faces_leaving_a_line) | test(a_crease_under_the_carrier_and_under_the_bisecting) | test(the_graph_does_not_run_on_along_an_edge)' 2>&1 | grep -E "^\s+(PASS|FAIL) |error\[|panicked at|^\s+Summary" 
done
cp /tmp/claude-0/-home-user-cad/669f31be-89aa-58a9-9b17-d38cc3eac6ad/scratchpad/probe_injective.rs crates/topo/src/injective.rs
echo DONE

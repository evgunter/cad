P=/tmp/claude-0/s/048966761900/scratchpad/probes-d/i; cd /root/.local/share/cad-work/review-d/crates/geom-brep
for i in 0 1 2 3 4 5; do for e in 1e-6 1e-9; do echo "$i $e"; done; done | xargs -P 3 -L1 bash -c 'RB_ONLY=$0 CAD_TOLERANCE_EPS=$1 timeout 1500 '$P'/../../rci cone_pair_section::review_i_grazes --exact --nocapture > '$P'/i_graze_$1_$0.log 2>&1'

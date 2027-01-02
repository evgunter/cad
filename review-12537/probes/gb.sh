P=/tmp/claude-0/s/048966761900/scratchpad/probes-d/i; cd /root/.local/share/cad-work/review-d/crates/geom-brep; B=$P/../../gbi
CAD_TOLERANCE_EPS=1e-9 timeout 110 $B review_i_centred --nocapture > $P/i_centred_1e-9.log 2>&1 &
for e in 1e-6 1e-9 1.37e-12; do RI_N=${N:-8000} CAD_TOLERANCE_EPS=$e timeout 110 $B review_i_cut --nocapture > $P/i_clear_$e.log 2>&1 & done; wait
tail -12 $P/i_centred_1e-9.log; for e in 1e-6 1e-9 1.37e-12; do echo "== $e"; grep -c BAD $P/i_clear_$e.log; grep BAD $P/i_clear_$e.log | head -5; grep REFUSED $P/i_clear_$e.log | head -5;  grep -E "^ *[0-9]+ (past|gap|meets)|slowest" $P/i_clear_$e.log;  tail -3 $P/i_clear_$e.log; done

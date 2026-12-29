D=/tmp/claude-0/s/229924427431/scratchpad/t3-review; . $D/env.sh
# before the change: both questions off
T3_MUT=novertex,noedge $BIN --nocapture zz_rectangles_and_circles > $D/base_rect.log 2>&1
for eps in 1e-6 1.37e-12; do
 for t in zz_small_circles zz_rectangles_and_circles zz_three_sections; do CAD_TOLERANCE_EPS=$eps timeout 900 $BIN --nocapture $t > $D/$t.$eps.log 2>&1; done
done
# the PR's rows, timed, then each planted fault
cd /root/.local/share/cad-work/lm-t3-review/crates/sweep
/usr/bin/env time -f %es true 2>/dev/null
for r in $($BIN --list 2>/dev/null | grep "a_fold_that_is_cut.*: test" | sed 's/: test//'); do s=$(date +%s.%N); $BIN --exact $r > /dev/null 2>&1; echo "$r rc $? $(echo "$(date +%s.%N)-$s" | bc)"; done > $D/new_rows.log
for m in novertex noedge nonormal flatfold wrongend wrongturnend noclassless askopen nogate undecidedpasses pinchpasses oneend anyturn anyrung novtxguard; do
 T3_MUT=$m $BIN a_fold_that_is_cut a_seam_that_turns > $D/mut_$m.log 2>&1; echo "$m: $(grep -E '^test .*FAILED' $D/mut_$m.log | sed 's/test //;s/ \.\.\. FAILED//' | tr '\n' ' ')"
done > $D/mutants_sweep.log

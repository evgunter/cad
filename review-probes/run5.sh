D=/tmp/claude-0/s/229924427431/scratchpad/t3-review; . $D/env.sh; cd crates/sweep
for m in novertex noedge nonormal flatfold wrongend wrongturnend noclassless askopen nogate undecidedpasses pinchpasses oneend anyturn anyrung novtxguard; do
 T3_MUT=$m $BIN a_fold_that_is_cut > $D/mut_$m.log 2>&1; echo "$m: $(grep -E '^test .*FAILED$' $D/mut_$m.log | sed 's/test .*:://;s/ \.\.\. FAILED//' | grep -v result | tr '\n' ' ')"
done > $D/mutants_sweep.log
T3_MUT=novtxguard $BIN --nocapture zz_small_circles > $D/fixed_small.log 2>&1
T3_MUT=novtxguard $BIN --nocapture zz_three_sections > $D/fixed_three.log 2>&1

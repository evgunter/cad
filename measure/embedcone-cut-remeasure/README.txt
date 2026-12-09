MEASUREMENT ONLY (embedcone/cut-remeasure-measure). Main 40a4c3e886 + the census door
harness f197a4dc77 + read-only prints (TMPBOTH, BOTHSTUCK, ROWS, TMPLIFT in injective.rs)
+ the bodies tmp_row1/2/3 at the end of
crates/sweep/tests/self_intersection_proves_injectivity.rs. Release build, default eps.

Repeat (binary B = cargo test --release -p sweep --test all --no-run):
  row 1: TMP_GATE=1 TMP_POSES=1 $B --ignored --exact self_intersection_proves_injectivity::tmp_row1_partial_revolve_cuts --nocapture --test-threads 1
         (TMP_THETA=<θ> TMP_CUT=<0..3> narrow it)
  row 2: TMP_GATE=1 TMP_BOTH=1 TMP_LIFT=1 $B --ignored --exact self_intersection_proves_injectivity::tmp_row2_wall_cuts --nocapture --test-threads 1
  row 3: TMP_BOTH=1 TMP_POSES=1 $B --ignored --exact self_intersection_proves_injectivity::tmp_row3_cap_cuts --nocapture --test-threads 1
  census: TMP_GATE=1 $B --exact --nocapture --test-threads 4 $(cat census-tests.txt)        (225 tests)
          then the 16 tests with a vertex refusal again with --test-threads 1 (census-vertex-tests.txt)
          so each census ask's TMPREFUSE precedes its TMPGATE; python3 classify.py census-seq.log

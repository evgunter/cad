S=/tmp/j4; n=$1; G=$(grep Executable $S/b4x.log | grep geom_brep | sed 's/.*(\(.*\))/\1/'); P=$(grep Executable $S/b4x.log | grep profile | sed 's/.*(\(.*\))/\1/')
f(){ grep -E "^test .*FAILED|^test result" | sed 's/.*rows:://;s/.*differential:://;s/ \.\.\. FAILED//;s/; 0 ignored.*//' | tr '\n' ' '; }
cd $S/mut/crates/geom-brep; a=$(MUT=$n CAD_FUZZ_SEED=0x77 $G --test-threads 1 in_one_plane_rows found_meeting_rows 2>&1 | f)
cd ../profile; b=$(MUT=$n CAD_FUZZ_SEED=0x77 $P --test-threads 1 plane_differential --skip every_ 2>&1 | f)
echo "$n | $a| $b" >> $S/mut3.out

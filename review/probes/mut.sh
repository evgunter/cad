S=/tmp/j4; n=$1; cd $S/mut/crates/geom-brep
G=$(ls $S/tmut/debug/deps/geom_brep-* | grep -v '\.' | head -1); P=$(ls $S/tmut/debug/deps/profile-* | grep -v '\.' | head -1)
a=$(MUT=$n CAD_FUZZ_SEED=0x77 $G --test-threads 1 in_one_plane_rows 2>&1 | grep -E "^test .*FAILED" | sed 's/.*rows:://;s/ \.\.\..*//' | tr '\n' ' ')
cd ../profile; b=$(MUT=$n CAD_FUZZ_SEED=0x77 $P --test-threads 1 plane_differential 2>&1 | grep -E "^test .*FAILED" | sed 's/.*differential:://;s/ \.\.\..*//' | tr '\n' ' ')
echo "$n | $a| $b" >> $S/mut.out

S=$1; export CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
for w in head base; do cd /home/user/r$w; CARGO_TARGET_DIR=/home/user/t$w cargo test -p editor-core --test zn --no-run > $S/e-$w.log 2>&1; B=$(grep -o "/home/user/t$w[^)]*" $S/e-$w.log|tail -1); cp $B $S/zn-$w; done; echo ALLDONE >> $S/e-base.log

S=$1; export CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for w in head base; do cd /home/user/r$w; CARGO_TARGET_DIR=/home/user/zz3$w cargo test -p sweep --test zz --no-run > $S/z3-$w.log 2>&1; B=$(grep -o '/home/user/zz3[^)]*' $S/z3-$w.log|tail -1); cp $B $S/zz-${w}3; done
echo ALLDONE >> $S/z3-base.log

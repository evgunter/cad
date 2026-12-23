S=/tmp/claude-0/s/894023060889/scratchpad; n=$1; shift; mkdir -p $S/tt-$n; rm -f $S/pr-$n.log; cd /home/user/restask-meas/demos/tour
export NEXTEST_TEST_NAME=x; env "$@" TMPDIR=$S/tt-$n RESTASK_LOG=$S/pr-$n.log $S/walk-meas > $S/pr-$n.out 2> $S/pr-$n.err; echo "exit $?" >> $S/pr-$n.err

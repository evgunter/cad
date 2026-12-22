#!/bin/bash
# usage: mutants.sh BIN
BIN=$1
OUT=/tmp/claude-0/s/074324111462/scratchpad/mut
mkdir -p $OUT
cd /tmp/claude-0/s/074324111462/scratchpad/wt/crates/sweep
run() { # name, env...
  name=$1; shift
  ( time env "$@" $BIN a_thin_slabs_end_face_is_read_whole --test-threads 3 ) > $OUT/$name.log 2>&1
  echo "$name: $(grep -E '^test .*(ok|FAILED)$' $OUT/$name.log | sed 's/test a_thin_slabs_end_face_is_read_whole:://' | tr '\n' ';') $(grep real $OUT/$name.log)" >> $OUT/summary.txt
}
: > $OUT/summary.txt
run base THIN_X=0
run base_probe THIN_PROBE=1
run off THIN_MUTANT=off
run off_e6 THIN_MUTANT=off CAD_TOLERANCE_EPS=1e-6
run off_e12 THIN_MUTANT=off CAD_TOLERANCE_EPS=1e-12
run half THIN_MUTANT=half
run strict THIN_MUTANT=strict
run nowhole THIN_MUTANT=nowhole
run factor1 THIN_MUTANT=factor1
run widen THIN_TMUT=widen
run loose_atband THIN_TMUT=loose_atband
run loose_clear THIN_TMUT=loose_clear
run drop_pose THIN_TMUT=drop_pose
run base_e6 CAD_TOLERANCE_EPS=1e-6
run base_e12 CAD_TOLERANCE_EPS=1e-12
echo DONE >> $OUT/summary.txt

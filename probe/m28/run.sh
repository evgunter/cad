#!/bin/bash
# run.sh DOC N K ARM MODE REP [W] [LEAVES]   MODE: lean|full
set -u
DOC=$1 N=$2 K=$3 ARM=$4 MODE=$5 REP=$6 W=${7:-0.05} LEAVES=${8:-64}
BIN=$(ls -t /home/user/readcost-target/release/deps/all-* | grep -v '\.d$' | head -1)
tag=$DOC-n$N-k$K-w$W-L$LEAVES-$ARM-$MODE-$REP
out=/home/user/readcost-scratch/runs/$tag
rm -f $out.m28
envs=(M28_DOC=$DOC M28_N=$N M28_K=$K M28_W=$W M28_LEAVES=$LEAVES BOXFINISH_M28=$out.m28)
[ "$MODE" = lean ] && envs+=(BOXFINISH_M28_LEAN=1)
case $ARM in
  off) ;;
  on) envs+=(BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1 BOXFINISH_M16_VALUES=1);;
  m17) envs+=(BOXFINISH_M17=/dev/null);;
  vals) envs+=(BOXFINISH_M17=/dev/null BOXFINISH_M16_VALUES=1);;
  on1) envs+=(BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M16_VALUES=1);;
  onnv) envs+=(BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1);;
  sel) envs+=(BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1 BOXFINISH_M28_SEL=1);;
  all) envs+=(BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1 BOXFINISH_M16_VALUES=1 BOXFINISH_M28_ALL=1);;
esac
env "${envs[@]}" $BIN --ignored --exact boxfinish_m28_probe::m28_drive --nocapture --test-threads 1 > $out.out 2>&1
grep M28RESULT $out.out | sed "s/^/$tag\t/" || { echo "$tag FAILED"; tail -5 $out.out; }

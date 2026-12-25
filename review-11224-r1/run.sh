#!/bin/bash
# run.sh <head|main> <tag> <eps> <from> <to> [ENV=..]
w=$1 t=$2 e=$3 a=$4 b=$5; shift 5
env CAD_TOLERANCE_EPS=$e REF=1 "$@" probe-$w/target/release/r1probe $a $b > out/$t-$w-$a.txt 2>out/$t-$w-$a.err

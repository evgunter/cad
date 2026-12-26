#!/bin/bash
# runc.sh <tag> <eps> <from> <to> [ENV]: the instrumented probe, checks to .err
t=$1 e=$2 a=$3 b=$4; shift 4
timeout 1500 env REF=1 R1C=1 CAD_TOLERANCE_EPS=$e "$@" bin2/probe $a $b > out/$t-h2-$a.txt 2>out/$t-h2-$a.err

#!/bin/bash
# run.sh <head|main> <eps> <tag>  (env passes through)
R=~/.local/share/cad-work/review-cone-held; cd $R
export CAD_TOLERANCE_EPS=$2 FIXTURES=$R/scratch/fixtures.txt MARGINS=$R/logs/$1-$2$3.margins
scratch/corpus-$1 > logs/$1-$2$3.out 2> logs/$1-$2$3.err; echo EXIT $? >> logs/$1-$2$3.err

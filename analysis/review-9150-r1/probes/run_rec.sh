#!/bin/bash
W=~/.local/share/cad-work/review-9150-r1
mkdir -p $W/rec
for t in head base; do
  if [ $t = head ]; then dir=/home/user/cad; else dir=$W/base; fi
  rm -f $W/rec/$t.tsv
  cd $dir && CAD_FUZZ_SEED=0x5eed REVIEW_REC=$W/rec/$t.tsv REVIEW_OUT=$W/rec cargo nextest run -p geom-brep -p topo --profile ci > $W/rec/$t.log 2>&1
  echo "exit $?" >> $W/rec/$t.log
done

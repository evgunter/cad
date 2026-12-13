#!/bin/bash
# usage: fuzz.sh <label> <dir>; runs the window oracle fuzzer at each seed in seeds.txt
W=~/.local/share/cad-work/review-9157
cd $2; export CARGO_TARGET_DIR=/home/user/cad/target
for s in $(cat $W/seeds.txt); do
  CAD_FUZZ_SEED=$s cargo nextest run -p geom-brep --lib -E 'test(=curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance)' --no-capture > $W/fuzz-$1-$s.log 2>&1
  rc=$?; echo "$1 $s exit=$rc $(grep -c '\[fuzz\]' $W/fuzz-$1-$s.log) $(grep -m1 -o 'seed=0x[0-9a-f]*' $W/fuzz-$1-$s.log)" >> $W/fuzz.log
  [ $rc -ne 0 ] && grep -E "panicked|contradicted|draw" $W/fuzz-$1-$s.log | head -6 | cut -c1-400 >> $W/fuzz.log
done
# three unpinned runs too, to see the seed print
for i in 1 2 3; do cargo nextest run -p geom-brep --lib -E 'test(=curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance)' --no-capture > $W/fuzz-$1-rand$i.log 2>&1; echo "$1 random exit=$? $(grep -m1 -o 'seed=0x[0-9a-f]*' $W/fuzz-$1-rand$i.log)" >> $W/fuzz.log; done

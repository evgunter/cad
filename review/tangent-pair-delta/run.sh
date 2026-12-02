#!/bin/bash
# baseline + each mutant over topo lib `injective::` rows
cd /home/user/cad
OUT=review/tangent-pair-delta/out; mkdir -p $OUT
for m in base chord negheading aminusb always alwaysown nodir runlength ownlength ownlength9 acrossflip; do
  git checkout -q -- crates/topo/src/injective.rs
  [ $m != base ] && python3 review/tangent-pair-delta/mutate.py $m
  cargo test -p topo --lib injective:: 2>&1 | grep -E "^test .* FAILED|^test result|^error" > $OUT/$m.txt
  echo "$m done: $(tail -1 $OUT/$m.txt)" >> $OUT/progress.txt
done
git checkout -q -- crates/topo/src/injective.rs
echo ALLDONE >> $OUT/progress.txt

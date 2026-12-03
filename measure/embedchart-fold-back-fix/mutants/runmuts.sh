#!/bin/bash
# fold-back fix pass: baseline then each mutant over injective:: rows.
S=/tmp/claude-0/-home-user-cad/67a9c130-212f-512f-9743-ef1792e74fba/scratchpad
F=/home/user/cad/crates/topo/src/injective.rs
export CARGO_TARGET_DIR=/home/user/fold-target
cd /home/user/cad
cp $F $S/injective.orig.rs
out=$S/muts.out; : > $out
run() {
  name=$1; shift
  cp $S/injective.orig.rs $F
  if [ $# -gt 0 ]; then python3 $S/muts.py "$@" || { echo "$name APPLY-FAILED" >> $out; return; }; fi
  cargo nextest run -p topo --lib -E 'test(injective::)' --no-fail-fast > $S/mut-$name.log 2>&1
  if grep -q '^error' $S/mut-$name.log; then echo "$name BUILD-FAILED" >> $out; return; fi
  sum=$(grep -E '^ *Summary' $S/mut-$name.log | tail -1)
  fails=$(grep -E '^ *FAIL ' $S/mut-$name.log | sed -E 's/.*injective::[a-z_]+::/ /' | sort -u | tr '\n' ' ')
  echo "$name | $sum | $fails" >> $out
}
run baseline
for m in "$@"; do run $m ${m//+/ }; done
cp $S/injective.orig.rs $F
echo ALLDONE >> $out

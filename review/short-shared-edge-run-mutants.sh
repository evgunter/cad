#!/bin/bash
cd /home/user/cad
S=/tmp/claude-0/s/561592037546/scratchpad
for m in "$@"; do
  python3 $S/mutants.py $m $S/injective.probed.rs || { echo "MUTANT $m apply failed"; continue; }
  echo "=== MUTANT $m" 
  cargo nextest run -p topo --lib --no-fail-fast -E 'test(/injective::/)' --success-output never 2>&1 | grep -E "^\s+FAIL|Summary|error\[|error:" | sort -u
done
cp $S/injective.probed.rs crates/topo/src/injective.rs
echo ALLDONE

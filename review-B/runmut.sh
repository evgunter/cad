#!/bin/bash
cd /home/user/cad
SP=/tmp/claude-0/-home-user-cad/07bc111c-d557-50dc-8590-dc66c5a18e38/scratchpad
for m in "$@"; do
  git checkout -q crates/topo/src/injective.rs
  python3 $SP/mut.py $m || { echo "$m APPLY FAIL"; continue; }
  CARGO_PROFILE_DEV_OPT_LEVEL=1 timeout 1500 cargo test -p topo --lib injective:: > $SP/$m.log 2>&1
  echo "== $m: $(grep -E '^test result' $SP/$m.log)"; grep -E "^    injective::|FAILED|panicked|error\[" $SP/$m.log | head -20
done
git checkout -q crates/topo/src/injective.rs

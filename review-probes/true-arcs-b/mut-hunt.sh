#!/bin/bash
S=/tmp/claude-0/s/898844252632/scratchpad
export CARGO_TARGET_DIR=$S/tgt-head CARGO_INCREMENTAL=0 RUST_MIN_STACK=8388608 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cd $S/head
run() {
  name=$1; file=$2
  cp $file $S/orig.rs
  python3 - "$file" "$3" "$4" <<'PY'
import sys
f,old,new=sys.argv[1:4]
s=open(f).read()
assert s.count(old)==1
open(f,'w').write(s.replace(old,new))
PY
  (cd $S/probe && HUNT_ONLY=least,three-late HUNT_OUT=$S/hunt-mut-$name.txt cargo test --offline --test hunt -- --nocapture 2>&1 | grep "flagged\|test result\|WRONG\|want" | cut -c1-300) > $S/hunt-mut-$name.log 2>&1
  cp $S/orig.rs $file
  echo "HUNT $name done"
}
run inside-between-minted crates/topo/src/boolean/pinch.rs '                On::Inside => return Ok(Holds::Between(ends)),' '                On::Inside => true,'
run odd-count-not-a-limit crates/topo/src/boolean/mod.rs '                .filter(|_| odd)' '                .filter(|_| odd && false)'
echo ALL DONE

#!/bin/bash
# Applies each mutant to the head worktree in turn, runs the PR's four sweep
# rows through the probe crate, and restores the file.
S=/tmp/claude-0/s/898844252632/scratchpad
export CARGO_TARGET_DIR=$S/tgt-head CARGO_INCREMENTAL=0 RUST_MIN_STACK=8388608 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cd $S/head
run() { # name file python-edit
  name=$1; file=$2
  cp $file $S/orig.rs
  python3 - "$file" "$3" "$4" <<'PY'
import sys
f,old,new=sys.argv[1:4]
s=open(f).read()
assert s.count(old)==1, (old, s.count(old))
open(f,'w').write(s.replace(old,new))
PY
  if [ $? -ne 0 ]; then echo "MUTANT $name: did not apply"; cp $S/orig.rs $file; return; fi
  (cd $S/probe && cargo test --offline --test pr_rows 2>&1 | grep "^test \|test result\|error" ) > $S/mut-$name.log 2>&1
  echo "MUTANT $name:"; cat $S/mut-$name.log
  cp $S/orig.rs $file
}
P=crates/topo/src/boolean/pinch.rs
run crossing-elsewhere-kept $P '        Ok(Holds::Elsewhere)
    }' '        Ok(Holds::Here)
    }'
run overlap-as-read $P '        if pa.is_none() && pb.is_none() {
            return Ok(Overlap::AsRead);
        }' '        if pa.is_none() || pb.is_none() || true {
            return Ok(Overlap::AsRead);
        }'
run read-point-reads-nothing $P '            if passes.len() < 2 {
                continue;
            }' '            if passes.len() < 2 || true {
                continue;
            }'
run runs-inside-always $P '        let Some(pinched) = self.get(operand, vertex, face) else {
            return Ok(true);
        };
        for arc in pinched.at(vertex) {
            let in_band = |_| ArcInBand {' '        let Some(pinched) = self.get(operand, vertex, face) else {
            return Ok(true);
        };
        if true { return Ok(true); }
        for arc in pinched.at(vertex) {
            let in_band = |_| ArcInBand {'
run inside-between-minted $P '                On::Inside => return Ok(Holds::Between(ends)),' '                On::Inside => true,'
run odd-count-not-a-limit crates/topo/src/boolean/mod.rs '                .filter(|_| odd)' '                .filter(|_| odd && false)'
echo ALL DONE

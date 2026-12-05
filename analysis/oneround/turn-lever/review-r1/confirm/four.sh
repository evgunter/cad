#!/bin/bash
cd /home/user/cad-clean
export CARGO_TARGET_DIR=/home/user/tgt-mut CARGO_INCREMENTAL=0
until grep -q "^done" /home/user/rv/k/three.txt; do sleep 10; done
out=/home/user/rv/k/four.txt; : > $out
git checkout -- .
python3 - <<'PY'
import re
f="crates/topo/src/pcurves/decision.rs"; s=open(f).read()
a="Ok(geom_core::Decided { .. }) => Err(stop),"; assert s.count(a)==1
s=s.replace(a,"Ok(_) => Err(stop),")
m=re.search(r"const SINGULAR_TURN: [^;]*?;",s,re.S); old=m.group(0)
new=old.replace("EverySign","ZeroAsPositive"); assert new.count("ZeroAsPositive")==2
open(f,"w").write(s.replace(old,new,1))
PY
cargo check -p topo --lib > /home/user/rv/k/collapse2.log 2>&1; echo "collapse check rc=$? $(grep -m2 '^error' /home/user/rv/k/collapse2.log | tr '\n' ' ' | cut -c1-200)" >> $out
CAD_FUZZ_SEED=0x2 cargo nextest run --profile ci -p topo --no-fail-fast -E 'test(/singular|turn|mark|period|pcurve/)' > /home/user/rv/k/collapse2-test.log 2>&1; echo "collapse tests rc=$? $(grep -E '^\s+Summary|^\s+FAIL \[' /home/user/rv/k/collapse2-test.log | sort -u | head -8 | tr '\n' ';' | cut -c1-700)" >> $out
git checkout -- .
echo done >> $out

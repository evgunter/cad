#!/bin/bash
cd /home/user/cad
export CARGO_TARGET_DIR=/home/user/tgt-head CARGO_INCREMENTAL=0
until grep -q "^done" /home/user/rv/k/five.txt; do sleep 10; done
out=/home/user/rv/k/six.txt; : > $out
for div in 16.0 64.0; do
python3 - $div <<'PY'
import sys
f="crates/topo/src/cover.rs"; s=open(f).read()
a="let scale = (p - Point3::origin()).norm() + far;"; assert s.count(a)==1
open(f,"w").write(s.replace(a,a[:-1]+"; let scale = scale / T::from_f64(%s);"%sys.argv[1]))
PY
for e in 1e-9 1e-12; do CAD_TOLERANCE_EPS=$e CAD_FUZZ_SEED=0x2 cargo nextest run --profile ci -p sweep -E 'test(far_bodies_covers_hold_their_vertices_r1)' --no-capture > /home/user/rv/k/six-$div-$e.log 2>&1; echo "charge/$div eps=$e rc=$? lines=$(grep -c '^FAR' /home/user/rv/k/six-$div-$e.log) notclean=$(grep '^FAR' /home/user/rv/k/six-$div-$e.log | grep -vc 'positive=0 negative=0 logged-undecided=0')" >> $out; done
git checkout -- crates/topo/src/cover.rs
done
echo done >> $out

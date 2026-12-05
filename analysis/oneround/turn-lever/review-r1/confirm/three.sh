#!/bin/bash
cd /home/user/cad-clean
export CARGO_TARGET_DIR=/home/user/tgt-mut CARGO_INCREMENTAL=0
until grep -q "^done" /home/user/rv/k/two.txt; do sleep 10; done
out=/home/user/rv/k/three.txt; : > $out
while read file name; do
  git checkout -- .
  python3 - "$file" "$name" <<'PY'
import sys,re
f,n=sys.argv[1],sys.argv[2]
s=open(f).read()
m=re.search(r"const "+n+r": [^=]*?ReachRows<[^>]*?EverySign> = [^;]*?;",s,re.S)
assert m,n
old=m.group(0); new=re.sub(r"(crate::)?EverySign","crate::ZeroAsPositive",old)
assert new.count("ZeroAsPositive")==2,(n,new)
open(f,"w").write(s.replace(old,new,1))
PY
  cargo check -p geom-brep -p topo --lib > /home/user/rv/k/3$name.log 2>&1; rc=$?
  echo "$name rc=$rc :: $(grep -A2 '^error\[' /home/user/rv/k/3$name.log | grep -E '^error|-->' | tr '\n' ' ' | cut -c1-300)" >> $out
done <<'L'
crates/geom-brep/src/enters.rs ENTERS_MATERIAL_ROWS
crates/geom-brep/src/dihedral.rs DIHEDRAL_WEDGE_ROWS
crates/geom-brep/src/dihedral.rs TANGENT_SECOND_ORDER_ROWS
crates/geom-brep/src/dihedral.rs TANGENT_TUBE_MARGIN_ROWS
L
git checkout -- .
echo done >> $out

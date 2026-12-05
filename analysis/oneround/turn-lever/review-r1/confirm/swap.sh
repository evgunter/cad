#!/bin/bash
cd /home/user/cad-clean
export CARGO_TARGET_DIR=/home/user/tgt-mut CARGO_INCREMENTAL=0
out=/home/user/rv/k/swap.txt; : > $out
git checkout -- .
cargo check -p geom-brep -p topo --lib > /home/user/rv/k/base.log 2>&1; echo "baseline rc=$?" >> $out
while read file name; do
  git checkout -- .
  python3 - "$file" "$name" <<'PY'
import sys,re
f,n=sys.argv[1],sys.argv[2]
s=open(f).read()
m=re.search(r"const "+n+r": [^=]*?ReachRows<[^>]*?(EverySign|ZeroAsPositive)>",s)
assert m,n
old=m.group(0); new=old.replace("EverySign","@@").replace("ZeroAsPositive","EverySign").replace("@@","ZeroAsPositive")
open(f,"w").write(s.replace(old,new,1))
PY
  cargo check -p geom-brep -p topo --lib > /home/user/rv/k/$name.log 2>&1; rc=$?
  echo "$name rc=$rc errors=$(grep -c '^error\[' /home/user/rv/k/$name.log) first=$(grep -m1 -A3 '^error\[' /home/user/rv/k/$name.log | tr '\n' ' ' | cut -c1-200)" >> $out
done <<'L'
crates/topo/src/boolean/reduce.rs TOUCH_SHEETS_PART
crates/topo/src/boolean/join.rs RIM_FACE_OPPOSED
crates/topo/src/boolean/slit.rs RIDER_WALL_BEND_ACROSS_ROWS
crates/topo/src/boolean/slit.rs RIDER_WALL_SIDE_ROWS
crates/topo/src/pcurves/decision.rs SINGULAR_TURN
crates/geom-brep/src/enters.rs ENTERS_MATERIAL_ROWS
crates/geom-brep/src/dihedral.rs DIHEDRAL_WEDGE_ROWS
crates/geom-brep/src/dihedral.rs TANGENT_SECOND_ORDER_ROWS
crates/geom-brep/src/dihedral.rs TANGENT_TUBE_MARGIN_ROWS
L
git checkout -- .
echo done >> $out

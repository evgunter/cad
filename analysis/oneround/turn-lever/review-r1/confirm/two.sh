#!/bin/bash
cd /home/user/cad-clean
export CARGO_TARGET_DIR=/home/user/tgt-mut CARGO_INCREMENTAL=0
until grep -q "^done" /home/user/rv/k/swap.txt; do sleep 10; done
out=/home/user/rv/k/two.txt; : > $out
chk(){ cargo check -p topo -p sweep --lib > /home/user/rv/k/$1.log 2>&1; rc=$?; echo "$1 rc=$rc :: $(grep -E '^error' /home/user/rv/k/$1.log | sort | uniq -c | tr '\n' ';' | cut -c1-400)" >> $out; }
git checkout -- .
cat >> crates/topo/src/lib.rs <<'R'
#[derive(Clone, Copy)]
struct R1Seal;
impl geom_brep::Acts for R1Seal {
    type Answer = ();
    fn alike(_: geom_core::Sign) -> bool { true }
    fn answer(_: geom_core::Decided) {}
}
R
chk seal
i=0
for ty in "f64" "geom_core::Interval" "geom_core::Sym<f64>" "geom_core::Sym<geom_core::Interval>" "geom_core::Dual<f64>" "geom_core::Dual<geom_core::Interval>" "geom_core::Sym<geom_core::Dual<geom_core::Interval>>" "geom_core::Dual<geom_core::Sym<geom_core::Interval>>" "geom_core::Dual<geom_core::Dual<f64>>"; do
  i=$((i+1)); git checkout -- .
  printf 'fn r1_lanes<T: geom_brep::ScalarLanes>() {}\n#[allow(dead_code)]\nfn r1_ask() { r1_lanes::<%s>(); }\n' "$ty" >> crates/topo/src/lib.rs
  cargo check -p topo --lib > /home/user/rv/k/lane$i.log 2>&1; echo "lanes $ty rc=$? $(grep -m1 '^error' /home/user/rv/k/lane$i.log | cut -c1-160)" >> $out
done
while read file fn old; do
  git checkout -- .
  python3 - "$file" "$fn" "$old" <<'PY'
import sys,re
f,n,old=sys.argv[1:4]
s=open(f).read()
pat=re.compile(r"pub fn "+n+r"<T: geom_brep::ScalarLanes")
assert pat.search(s),n
open(f,"w").write(pat.sub("pub fn "+n+"<T: "+old,s,1))
PY
  chk relax_$fn
done <<'L'
crates/topo/src/instance.rs graft_disjoint geom_core::Decide
crates/topo/src/instance.rs graft_disjoint_all geom_core::Decide
crates/topo/src/boolean/voids.rs insert_void geom_core::Decide
crates/topo/src/boolean/voids.rs insert_voids geom_core::Decide
crates/topo/src/boolean/edge_join.rs joinable_vertices geom_core::Decide
crates/topo/src/edge_wedge.rs edge_wedge geom_core::Decide
crates/topo/src/edge_wedge.rs edge_wedge_description geom_core::Decide
crates/topo/src/chart_window.rs face_azimuth_window_traces geom_core::Decide
crates/sweep/src/blend/battery.rs run_battery geom_core::Decide
crates/sweep/src/blend/battery.rs run_battery_for geom_core::Decide
L
# collapse: Ok(_) + ZeroAsPositive on the singular turn
git checkout -- .
python3 - <<'PY'
f="crates/topo/src/pcurves/decision.rs"; s=open(f).read()
a="Ok(geom_core::Decided { .. }) => Err(stop),"; assert s.count(a)==1
s=s.replace(a,"Ok(_) => Err(stop),")
b="const SINGULAR_TURN: geom_brep::ReachRows<geom_brep::EverySign>"; assert s.count(b)==1
s=s.replace(b,"const SINGULAR_TURN: geom_brep::ReachRows<geom_brep::ZeroAsPositive>")
open(f,"w").write(s)
PY
chk collapse
cargo nextest run --profile ci -p topo --lib > /home/user/rv/k/collapse-test.log 2>&1; echo "collapse topo lib tests rc=$? $(grep -E '^\s+Summary|FAIL \[' /home/user/rv/k/collapse-test.log | sort -u | head -8 | tr '\n' ';' | cut -c1-600)" >> $out
# uncharged control
git checkout -- .
python3 - <<'PY'
f="crates/topo/src/cover.rs"; s=open(f).read()
a="let near = geom_core::running::distance_toward_zero(near, scale);"; assert s.count(a)==1
open(f,"w").write(s.replace(a,"let _ = scale;"))
PY
for e in 1e-9 1e-12; do CAD_TOLERANCE_EPS=$e cargo nextest run --profile ci -p topo --lib -E 'test(a_far_bricks_plane_covers_hold_their_vertices)' > /home/user/rv/k/uncharged-$e.log 2>&1; echo "uncharged eps=$e rc=$? $(grep -E '^\s+Summary|panicked' /home/user/rv/k/uncharged-$e.log | head -3 | tr '\n' ';' | cut -c1-300)" >> $out; done
git checkout -- .
echo done >> $out

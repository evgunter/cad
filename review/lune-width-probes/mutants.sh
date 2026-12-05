#!/bin/bash
cd /home/user/cad
S=/tmp/claude-0/s/974871215260/scratchpad/rlw
run() { $S/rows.sh $1; git checkout -q crates/topo/src/tied_vertex.rs crates/geom-brep/src/span_height.rs; }
# M1: lune reads nothing
python3 - <<'PY'
p='crates/topo/src/tied_vertex.rs'; s=open(p).read()
a=') -> Option<Result<(), TieRefused>> {\n'
assert s.count(a)==1; s=s.replace(a, a+'    if true { return None; }\n'); open(p,'w').write(s)
PY
run M1
# M3: span_height bounds x4
python3 - <<'PY'
p='crates/geom-brep/src/span_height.rs'; s=open(p).read()
a='lower: Margin::of(lower),'; b='upper: Margin::of(delta + bulge + carrier_bulge),'
assert s.count(a)==1 and s.count(b)==1
s=s.replace(a,'lower: Margin::of(lower * T::from_f64(4.0)),').replace(b,'upper: Margin::of((delta + bulge + carrier_bulge) * T::from_f64(4.0)),'); open(p,'w').write(s)
PY
run M3
# M4: zero_cause always Narrow
python3 - <<'PY'
p='crates/topo/src/tied_vertex.rs'; s=open(p).read()
a='    if curve_alike(x, y, size, band) {\n        TieRefused::CurveAlike'
assert s.count(a)==1; s=s.replace(a,'    if false && curve_alike(x, y, size, band) {\n        TieRefused::CurveAlike'); open(p,'w').write(s)
PY
run M4
# M5: zero_cause always CurveAlike
python3 - <<'PY'
p='crates/topo/src/tied_vertex.rs'; s=open(p).read()
a='    if curve_alike(x, y, size, band) {\n        TieRefused::CurveAlike'
assert s.count(a)==1; s=s.replace(a,'    if true || curve_alike(x, y, size, band) {\n        TieRefused::CurveAlike'); open(p,'w').write(s)
PY
run M5
echo ALLDONE > $S/mutants.done

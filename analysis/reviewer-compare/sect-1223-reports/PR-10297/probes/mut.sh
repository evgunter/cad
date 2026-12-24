cd /root/.local/share/cad-work/sect-respline/cad; export CARGO_TARGET_DIR=/home/user/sect-respline-target
U='test(the_faces_of_an_edge_read_one) + test(wiring_rows)'
OP='test(the_unit_ball_and_the_rod_read)'
go(){ echo "=== $1 $(date +%T)"; git diff --stat -- crates | cat
  local-scripts/with-build-slot.sh -- cargo nextest run -j 2 --build-jobs 2 -p topo --lib --no-fail-fast -E "$U" 2>&1 | grep -E "^error|FAIL|Summary|panicked|left:|right:|passes over" | sort -u | head -12
  local-scripts/with-build-slot.sh -- cargo nextest run --build-jobs 2 -p sweep --test all --no-fail-fast -E "$OP" 2>&1 | grep -E "^error|FAIL|Summary|panicked|left:|right:|passes over" | sort -u | head -12
  git checkout -q crates; }
go "T0 the frozen head"
sed -i 's/geom::carrier_speed::speed_sup(&e.carrier).to_meters/geom::carrier_speed::speed_range(\&e.carrier).1.to_meters/' crates/topo/src/props/quad_lane.rs
go "T2 the length bound reads the pair"
python3 - <<'P'
p='crates/topo/src/props/quad_lane.rs';s=open(p).read()
a='''    use geom_core::scalar_map::Reads as _;
    (carrier.read_brackets(), span.read_brackets())'''
assert s.count(a)==1
open(p,'w').write(s.replace(a,'    geom_core::scalar_map::Reads::read_brackets(&(carrier.clone(), span))'))
P
go "T5 a traversed carrier read as the pair, as before"
sed -i 's/carrier: carrier.read_brackets(),/carrier: { let c = core::cell::Cell::new(false); carrier.read_brackets_noting(\&c) },/' crates/geom-brep/src/props/mod.rs
go "T1 a loop edge's carrier read afresh"
python3 - <<'P'
p='crates/geom/src/scalar_lift.rs';s=open(p).read()
a='            Curve3::Periodic(n) => Curve3::Periodic(n.held_brackets()),\n            Curve3::Line(_)'
assert s.count(a)==1
open(p,'w').write(s.replace(a,'            Curve3::Periodic(_)\n            | Curve3::Line(_)'))
P
go "T6 a loop carrier read afresh, a clamped one held"
echo DONE $(date +%T); git status --short

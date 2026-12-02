import sys
p='crates/topo/src/injective.rs'
s=open(p).read()
def rep(a,b):
    global s
    assert s.count(a)==1,(a,s.count(a)); s=s.replace(a,b)
m=sys.argv[1]
H="""    if let &(Zero::Side(s, _) | Zero::Past(s, _) | Zero::Through(s, ..)) = &p.zero {"""
if m=='chord': rep(H, "    if let &(Zero::Side(s, _) | Zero::Past(s, _) | Zero::Through(s, ..)) = &p.zero && false {")
elif m=='negheading': rep("        return unit(vmid(across) * s.into());","        return unit(-(vmid(across) * s.into()));")
elif m=='nodir': rep("    let direction = away * onward * (reached.1 - reached.0).signum();","    let direction = 1.0; let _ = (away, onward);")
elif m=='always': rep("""        Ok(Sign::Positive) => Some(m.dot(d) / advance),
        _ => None,""","""        _ => Some(m.dot(d) / advance),""")
elif m=='aminusb': rep("    if apart.norm() >= sum.norm() {","    if true {")
elif m=='length':
    rep("""    match decide(
        SELF_INTERSECTION_GRAPH,
        Margin::sign_of(advance * at(direction)),
        Band::enclosure_sign(),
    ) {""","""    match interval_sign_as(advance * at(direction * (reached.1 - reached.0)), SELF_INTERSECTION_GRAPH, band).ok_or(()) {""")
    rep("    (t, m): (Vec3<Interval>, Vec3<Interval>),\n) -> Option<Interval> {","    (t, m): (Vec3<Interval>, Vec3<Interval>),\n    band: Band,\n) -> Option<Interval> {")
    rep("graph_run(piece, b, end, p.whole(), (t, m)))","graph_run(piece, b, end, p.whole(), (t, m), band))")
    rep("graph_run((0.98, 1.0), &b, end, image, (t, m))","graph_run((0.98, 1.0), &b, end, image, (t, m), band())")
    rep("graph_run((0.98, 1.0), &b, end, image, (yd, xd))","graph_run((0.98, 1.0), &b, end, image, (yd, xd), band())")
elif m=='tilt':
    # rotate the bisector 60 degrees about t (a random-ish tilt): any direction is supposed to be exact
    rep("fn bisector(hx: Vec3<f64>, hy: Vec3<f64>, t: Vec3<f64>) -> Option<Vec3<f64>> {\n",
        "fn bisector(hx: Vec3<f64>, hy: Vec3<f64>, t: Vec3<f64>) -> Option<Vec3<f64>> {\n    let m0 = bisector_true(hx, hy, t)?; let tu = unit(t)?; let w = tu.cross(m0);\n    let (sn, cs) = f64::sin_cos(1.0472); unit(m0 * cs + w * sn)\n}\nfn bisector_true(hx: Vec3<f64>, hy: Vec3<f64>, t: Vec3<f64>) -> Option<Vec3<f64>> {\n")
elif m=='tiltheading':
    rep("        return unit(vmid(across) * s.into());","        let h = vmid(across) * s.into(); return unit(h + Vec3::new(0.3, -0.5, 0.4) * h.norm());")
elif m=='chord2':
    rep(H, "    if let &(Zero::Side(s, _) | Zero::Past(s, _) | Zero::Through(s, ..)) = &p.zero && false {")
    rep('        assert!(h.z < -0.99, "the wall heads down, off its side: {h:?}");','        eprintln!("heading under mutant: {h:?}");')
else: raise SystemExit('?')
open(p,'w').write(s)

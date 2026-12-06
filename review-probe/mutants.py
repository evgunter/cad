import subprocess, sys, os
P='crates/geom/src/surfaces/support.rs'
base=open(P).read()
SIN="    (p * cos + q * sin) * ct + (q * cos - p * sin) * st\n}"
M={
 'M1-world-meanvalue': [("        let dot = |w: Vec3<Interval>| w.x * n.x + w.y * n.y + w.z * n.z;\n        let at = |p: Point3<Interval>| p.x * n.x + p.y * n.y + p.z * n.z;\n",
   "        let dot = |w: Vec3<Interval>| w.x * n.x + w.y * n.y + w.z * n.z;\n        let at = |p: Point3<Interval>| p.x * n.x + p.y * n.y + p.z * n.z;\n        if self.spline_chart().is_none() {\n            let (mu, mv) = (f64::midpoint(u.lo(), u.hi()), f64::midpoint(v.lo(), v.hi()));\n            let j = self.jet(u, v);\n            return Some(at(self.point_eval(mu, mv)) + (u - Interval::from_f64(mu)) * dot(j.du) + (v - Interval::from_f64(mv)) * dot(j.dv));\n        }\n")],
 'M2-leg-sign': [("let g = sinusoid(dot(frame.u_ref()), dot(frame.v_ref()), u);","let g = sinusoid(dot(frame.u_ref()), -dot(frame.v_ref()), u);")],
 'M3-origin-dropped': [("let (origin, a) = (at(frame.origin()), dot(frame.axis()));","let (origin, a) = (at(frame.origin()) * Interval::zero(), dot(frame.axis()));")],
 'M4-n-midpoint': [("        let dot = |w: Vec3<Interval>| w.x * n.x + w.y * n.y + w.z * n.z;\n","        let n = n.map(|i| Interval::from_f64(f64::midpoint(i.lo(), i.hi())));\n        let dot = |w: Vec3<Interval>| w.x * n.x + w.y * n.y + w.z * n.z;\n")],
 'M5-trig-ends-only': [("    let (st, ct) = (x - phase).sin_cos();\n","    let t = x - phase;\n    let (s0, c0) = Interval::from_f64(t.lo()).sin_cos();\n    let (s1, c1) = Interval::from_f64(t.hi()).sin_cos();\n    let (st, ct) = (s0.enclosure_hull(s1), c0.enclosure_hull(c1));\n")],
 'M6-two-phases': [("    let (sin, cos) = phase.sin_cos();\n","    let (sin, _) = phase.sin_cos();\n    let (_, cos) = (phase + Interval::from_f64(1e-3)).sin_cos();\n")],
 'M7a-tube-lo-end-only': [("end(g.lo()).enclosure_hull(end(g.hi()))","end(g.lo())")],
 'M7b-tube-hi-end-only': [("end(g.lo()).enclosure_hull(end(g.hi()))","end(g.hi())")],
 'M8-amplitude-at-midpoints': [("    let phase = Interval::from_f64(","    let (p, q) = (Interval::from_f64(mid(p)), Interval::from_f64(mid(q)));\n    let phase = Interval::from_f64(")],
 'M9-tube-g-midpoint-monotone': [("end(g.lo()).enclosure_hull(end(g.hi()))","{ let (lo, hi) = (end(g.lo()), end(g.hi())); Interval::from_bounds(lo.lo(), hi.hi()) }")],
 'M10-naive-sinusoid(degrade,sound)': [(SIN,"    let _ = (cos, sin, st, ct);\n    let (sx, cx) = x.sin_cos();\n    p * cx + q * sx\n}")],
 'M11-frame-meanvalue-cylinder(degrade,sound,pose-invariant)': [("Surface::Cylinder { radius, .. } => a * v + g * radius.get(),",
   "Surface::Cylinder { radius, .. } => { let mu = Interval::from_f64(f64::midpoint(u.lo(), u.hi())); let (b, c) = (dot(frame.u_ref()), dot(frame.v_ref())); let (s0, c0) = mu.sin_cos(); let (su, cu) = u.sin_cos(); a * v + (b * c0 + c * s0 + (u - mu) * (c * cu - b * su)) * radius.get() }")],
 'M12-phase-off-by-quarter(degrade,sound)': [("    let (sin, cos) = phase.sin_cos();\n","    let phase = phase + Interval::from_f64(0.78);\n    let (sin, cos) = phase.sin_cos();\n")],
 'M13-sinusoid-second-term-dropped': [(SIN,"    let _ = st;\n    (p * cos + q * sin) * ct\n}")],
}
names=sys.argv[1:] or list(M)
env=dict(os.environ)
for name in names:
    s=base
    for a,b in M[name]:
        assert s.count(a)==1,(name,a)
        s=s.replace(a,b)
    open(P,'w').write(s)
    r=subprocess.run(['cargo','nextest','run','--profile','ci','-p','geom','surfaces::support','--no-fail-fast'],capture_output=True,text=True,env=env)
    out=r.stdout+r.stderr
    lines=[l.strip() for l in out.splitlines() if (' FAIL ' in l or ' PASS ' in l or 'error' in l.lower()) and ('surfaces::support' in l or 'error' in l.lower())]
    seen=[]
    for l in lines:
        k=l.split('] ')[-1] if ']' in l else l
        tag=('FAIL ' if 'FAIL' in l else 'PASS ' if 'PASS' in l else '')+k
        if tag not in seen: seen.append(tag)
    print('==',name); print('\n'.join('   '+x for x in seen),flush=True)
    open(P,'w').write(base)

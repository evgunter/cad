import subprocess,os,re,sys
W=sys.argv[1]; S=os.path.dirname(W)
E='crates/profile/src/path/ellipse.rs';P='crates/profile/src/path.rs';L='crates/profile/src/lift.rs';H='crates/profile/src/path/shape.rs';G='crates/profile/src/seg.rs'
M=[('baseline',E,None,None),
('departure over the leg\'s own arm',P,'Some(arriving) => arriving.min(leaving_arm),','Some(_) => leaving_arm,'),
('departure over the arriving arm alone',P,'Some(arriving) => arriving.min(leaving_arm),','Some(arriving) => arriving,'),
('reverse departure taken',P,'if seg::junction_reverses(dir, leaves, arm, band).map_err(PathError::escalated)? {\n        return Err(PathError::JunctionCusp {\n            margin,\n            arm: arm_told,','if false {\n        return Err(PathError::JunctionCusp {\n            margin,\n            arm: arm_told,'),
('end lever is the start\'s',E,' arm: seg::ellipse_lever(ellipse, end, chord)',' arm: seg::ellipse_lever(ellipse, at, chord)'),
('a joint out reads the lever at its far end',P,'seg::ellipse_lever(built.ellipse, from, chord)','seg::ellipse_lever(built.ellipse, to, chord)'),
('validation reads the lever off the phase of nothing',G,'ellipse_lever(g.ellipse, p, self.len)','{ let _ = p; self.len }'),
('cusp off an ellipse refused',P,"matches!(before.leaving, Leaving::Line(_))\n                && matches!(v.leaving, Leaving::Line(_))","before.leaving.arc().is_none()\n                && v.leaving.arc().is_none()"),
('read-back never runs',P,'seg::read_back_ellipse(&built, start, end, band),','{ let _ = seg::read_back_ellipse(&built, start, end, band); Ok(()) },'),
('sweep to the ray and not the foot',E,'|p| origin + carrier.phase_at(p).get()','|p: Point2<T>| { let w: Vec2<T> = p - carrier.centre; origin + UnitVec2::normalized(Vec2::new(w.dot(carrier.principal.get()) / carrier.semi_u, w.dot(carrier.principal.quarter_turn().get()) / carrier.semi_v)).get() }'),
('factor read as a length again',E,'prove(Gate::PathStretchFactor, Margin::of(factor))','decide(Gate::PathStretchFactor, Margin::of(factor * reach), band)'),
('semi-axis along not gated',E,'[("along", carrier.semi_u), ("across", carrier.semi_v)]','[("across", carrier.semi_v)]'),
('lift drops the ratio',L,'[e.semi_u / e.semi_v, e.sweep.signum(), end.x, end.y]','[1.0, e.sweep.signum(), end.x, end.y]'),
('lift drops the end',L,'[e.semi_u / e.semi_v, e.sweep.signum(), end.x, end.y]','{ let _ = end; [e.semi_u / e.semi_v, e.sweep.signum(), 0.0, 0.0] }'),
('lift drops the way round',L,'[e.semi_u / e.semi_v, e.sweep.signum(), end.x, end.y]','[e.semi_u / e.semi_v, 1.0, end.x, end.y]'),
('lift compares the size again',L,'values.extend(ellipse_values(*p, e));','{ let _ = ellipse_values; values.extend([e.semi_u, e.semi_v, e.sweep]); }'),
('way out swapped',P,'way_out = by.way_out_reversed()','way_out = by.way_out()'),
]
env=dict(os.environ,CARGO_INCREMENTAL='1',CARGO_TARGET_DIR=S+'/mt')
for n,f,a,b in M:
    p=W+'/'+f; o=open(p).read()
    if a:
        c=o.count(a)
        if c!=1: print(n,'!! matches',c,flush=True); continue
        open(p,'w').write(o.replace(a,b))
    r=subprocess.run(['/home/user/cad/local-scripts/with-build-slot.sh','--','cargo','test','-p','profile','--test','all','--lib'],cwd=W,env=env,capture_output=True,text=True)
    r2=r
    out=r.stdout
    fails=re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M)
    if 'error: could not compile' in r.stderr or 'error[' in r.stderr: print(n,'BUILD FAIL',r.stderr[-600:],flush=True)
    else: print(n,'| failed',len(fails),fails[:8],re.findall(r'test result.*?;.*?;',out),flush=True)
    open(p,'w').write(o)

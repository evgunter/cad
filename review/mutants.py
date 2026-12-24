import subprocess,os,re,sys
W=sys.argv[1]; S=os.path.dirname(W)
E='crates/profile/src/path/ellipse.rs';P='crates/profile/src/path.rs';L='crates/profile/src/lift.rs';H='crates/profile/src/path/shape.rs';G='crates/profile/src/seg.rs'
M=[('baseline',E,None,None),
('winding flipped in the sweep',E,'sweep: center_sweep(a, b, origin, radius, winding)','sweep: -center_sweep(a, b, origin, radius, winding)'),
('winding ignored',E,'sweep: center_sweep(a, b, origin, radius, winding)','sweep: center_sweep(a, b, origin, radius, ArcSweep::Ccw)'),
('pull-back multiplies',E,'w.dot(principal.get()) / factor,','w.dot(principal.get()) * factor,'),
('semi-axes swapped',E,'semi_u: radius * factor,\n            semi_v: radius,','semi_u: radius,\n            semi_v: radius * factor,'),
('departure lever is the chord',E,'start_arm: seg::ellipse_lever(ellipse, at, chord)','start_arm: chord'),
('departure lever is the end\'s',E,'start_arm: seg::ellipse_lever(ellipse, at, chord)','start_arm: seg::ellipse_lever(ellipse, end, chord)'),
('end lever is the start\'s',E,' arm: seg::ellipse_lever(ellipse, end, chord)',' arm: seg::ellipse_lever(ellipse, at, chord)'),
('off-length unstretched',E,'(end_radius - radius) * (end_radius / Vec2::new(b.x / factor, b.y).norm())','{ let _ = (b, factor); end_radius - radius }'),
('off-length unsigned halved',E,'(end_radius - radius) * (end_radius /','(end_radius - radius) * T::from_f64(0.5) * (end_radius /'),
('lift drops .tangent()',L,'origin.push(src);\n                program.push(Step::Tangent);\n                origin.push(src);\n                program.push(ellipse_to(ellipse));','origin.push(src);\n                program.push(ellipse_to(ellipse));'),
('lift inverts the factor',L,'factor: ellipse.semi_u / ellipse.semi_v','factor: ellipse.semi_v / ellipse.semi_u'),
('departure not checked',P,'departure_check(bound, leg.start, leg.start_arm, tol)?;','let _ = (bound, departure_check::<T>);'),
('junction lever at the wrong end',P,'seg::ellipse_lever(built.ellipse, from, (to - from)','seg::ellipse_lever(built.ellipse, to, (to - from)'),
('seam lever at the wrong end',P,'built.ellipse,\n                a.at,','built.ellipse,\n                b.at,'),
('walk takes it for a circle',H,'walk.leg(i, Seg::Ellipse, false)','walk.leg(i, Seg::Arc, false)'),
('cusp off an ellipse refused',P,"matches!(before.leaving, Leaving::Line(_))\n                && matches!(v.leaving, Leaving::Line(_))","before.leaving.arc().is_none()\n                && v.leaving.arc().is_none()"),
('read-back never runs',P,'Curved::Ellipse(built) => (\n            seg::read_back_ellipse(&built, start, end, band),','Curved::Ellipse(built) => (\n            Ok(()),'),
('read-back level dropped',G,'let onto = ellipse.centre + (b - ellipse.centre) * level;','let _ = level; let onto = b;'),
('branch read back the other sense',G,'branch_reading(ellipse.sweep, built.turn, ellipse.semi_max(), band)','branch_reading(ellipse.sweep.abs(), ArcSweep::Ccw, ellipse.semi_max(), band)'),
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

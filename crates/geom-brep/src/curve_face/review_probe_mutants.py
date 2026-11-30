import subprocess,sys,os
os.environ['CARGO_TARGET_DIR']=os.path.expanduser('~/.local/share/cad-work/rev7920/target')
SPAN='crates/geom-brep/src/curve_pair/span.rs'
CD='crates/geom-brep/src/curve_face/carrier_distance.rs'
CR='crates/geom-brep/src/curve_face/cross.rs'
M={
 'M1 gap chord owned by the end':(SPAN,'            *chord = Some(read);','            if read.is_err() { return Ok(EndRule::At(which, None)); }\n            *chord = Some(read);'),
 'M2 run ignored':(SPAN,'if joined(which, (t, self.end(which).0)) {','if false && joined(which, (t, self.end(which).0)) {'),
 'M3a run always certified':(CD,'    let on = matches!(walk, Ok(None));','    let on = matches!(walk, Ok(None)) || true;'),
 'M3b run read to the escalation, not the zero':(CD,'''        match decide("curve_face_end_run", Margin::of(bound), band) {
            Ok(Sign::Zero) => Step::Settled,''','''        match decide("curve_face_end_run", Margin::of(bound), band) {
            Ok(Sign::Zero) | Err(_) => Step::Settled,'''),
 'M3c middle not read':(CD,'''            decide("curve_face_end_run_at", Margin::of(dist), band),
            Ok(Sign::Zero)
        ) {''','''            decide("curve_face_end_run_at", Margin::of(dist), band),
            Ok(_) | Err(_)
        ) {'''),
 'M3d slope term dropped':(CD,'dist.abs() + ell * slope + ell.powi(2) * curl * half','dist.abs() + ell.powi(2) * curl * half'),
 'M3e curvature term dropped':(CD,'dist.abs() + ell * slope + ell.powi(2) * curl * half','dist.abs() + ell * slope'),
 'M3f lipschitz halved':(CD,'let lipschitz = dist.abs() + ell;','let lipschitz = dist.abs() + ell * half;'),
 'M3g off-axis gate dropped':(CD,'''                    Ok(Sign::Positive)
                )
                .then(|| T::one() / axis_gap + bend)''','''                    Ok(_) | Err(_)
                )
                .then(|| bend)'''),
 'M5 only the start asked':(SPAN,'            for which in ENDS {\n                if joined','            for which in [SpanEnd::Start] {\n                if joined'),
 'M6 run asked only of a gap chord':(SPAN,'        if let Some((t, joined)) = root {','        if let (Some((t, joined)), true) = (root, chords.iter().any(|c| matches!(c, Some(Err(_))))) {'),
 'M7 run hull is the first root only':(CR,'(first, (lo.min(t), hi.max(t)))','(first, (lo, hi))'),
 'M8 budget 4':(CD,'const RUN_BUDGET: usize = 64;','const RUN_BUDGET: usize = 4;'),
 'M9 budget unbounded':(CD,'const RUN_BUDGET: usize = 64;','const RUN_BUDGET: usize = 1 << 20;'),
}
only=sys.argv[1:] 
for name,(f,a,b) in M.items():
    if only and not any(name.startswith(o) for o in only): continue
    s=open(f).read()
    if s.count(a)!=1:
        print(name,'PATTERN COUNT',s.count(a)); continue
    open(f,'w').write(s.replace(a,b))
    try:
        r=subprocess.run('cargo nextest run -p geom-brep --no-fail-fast -E "$(cat ~/.local/share/cad-work/rev7920/scratch/filter)" 2>&1 --no-capture | grep -E "^P6|^error" | head -5',shell=True,capture_output=True,text=True)
        print('==',name); print(r.stdout)
    finally:
        open(f,'w').write(s)

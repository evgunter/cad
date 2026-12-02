import subprocess,sys,os
os.environ['CARGO_TARGET_DIR']=os.path.expanduser('~/.local/share/cad-work/rev7920/target')
CD='crates/geom-brep/src/curve_face/carrier_distance.rs'
M={
 'A curvature term dropped':(CD,'let swing = ell * slope + ell.powi(2) * curl * T::from_f64(0.5);','let swing = ell * slope + ell.powi(2) * curl * T::from_f64(0.0);'),
 'B off-axis gate dropped':(CD,'off_axis(axis_gap).then(|| T::one() / axis_gap + bend)','Some(bend)'),
 'C lipschitz halved':(CD,'let (lo, hi) = (at - ell, at + ell);','let (lo, hi) = (at - ell * T::from_f64(0.5), at + ell * T::from_f64(0.5));'),
 'D slope term dropped':(CD,'let swing = ell * slope + ell.powi(2) * curl * T::from_f64(0.5);','let swing = ell.powi(2) * curl * T::from_f64(0.5);'),
}
for name,(f,a,b) in M.items():
    if sys.argv[1:] and name[0] not in sys.argv[1:]: continue
    s=open(f).read()
    if s.count(a)!=1: print(name,'PATTERN COUNT',s.count(a)); continue
    open(f,'w').write(s.replace(a,b))
    try:
        r=subprocess.run('cargo nextest run -p geom-brep --no-fail-fast -E "test(end_rule_rows) | test(span_rows) | test(pose_rows)" 2>&1 | grep -E "^\\s+FAIL|Summary|^error" | sort -u | head -12',shell=True,capture_output=True,text=True)
        print('==',name); print(r.stdout)
    finally:
        open(f,'w').write(s)

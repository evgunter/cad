import subprocess, sys, os
F='/home/user/cad/crates/topo/src/boolean/carrier_touch.rs'
orig=open(F).read()
M=[
 ('BASE','let half = T::from_f64(0.5);\n    let escalate','let half = T::from_f64(0.5);\n    let escalate'),
 ('A_no_inwalk_ball','''            match off((a, b)) {
                Ok(true) => {''','''            match off((a, b)).map(|_| false) {
                Ok(true) => {'''),
 ('B_no_end_band','            if at_end {\n','            if at_end && false {\n'),
 ('C_end_band_gap','''                        band
                    ),
                    Ok(Sign::Zero)
                )
            });''','''                        band
                    ),
                    Ok(Sign::Zero) | Err(_)
                )
            });'''),
 ('D_refusal_is_off','Err(e) if e.refusal().is_ok() => Ok(false),','Err(e) if e.refusal().is_ok() => Ok(true),'),
 ('E_start_end_only','let at_end = self.ends.iter().any(|&end| {','let at_end = self.ends.iter().take(1).any(|&end| {'),
 ('F_end_chord_no_ell','Margin::of((m - end).norm() + ell),','Margin::of((m - end).norm() + ell * T::zero()),'),
 ('G_ball_no_escalate','geom_core::bisect::reach(speed, (a, b)) + dist.abs() + escalate,','geom_core::bisect::reach(speed, (a, b)) + dist.abs() + escalate * T::zero(),'),
 ('H_ball_no_dist','geom_core::bisect::reach(speed, (a, b)) + dist.abs() + escalate,','geom_core::bisect::reach(speed, (a, b)) + escalate + dist.abs() * T::zero(),'),
]
env=dict(os.environ, CARGO_TARGET_DIR=os.path.expanduser('~/.local/share/cad-work/rev7876c/target'))
for name,old,new in M:
    assert orig.count(old)==1,(name,orig.count(old))
    open(F,'w').write(orig.replace(old,new))
    res=[]
    for eps in ['','1e-6','1e-12']:
        e=dict(env)
        if eps: e['CAD_TOLERANCE_EPS']=eps
        r=subprocess.run(['cargo','nextest','run','-p','topo','--no-fail-fast','carrier_touch_rows','face_reading'],cwd='/home/user/cad',env=e,capture_output=True,text=True)
        fails=sorted(set(l.split('::')[-1].strip() for l in r.stderr.splitlines() if l.strip().startswith('FAIL')))
        if 'could not compile' in r.stderr: fails=['COMPILE-ERROR']
        summ=[l.strip() for l in r.stderr.splitlines() if 'Summary' in l]
        res.append((eps or 'default',fails, summ[-1][:60] if summ and name=='BASE' else ''))
    print(name,res,flush=True)
    open(F,'w').write(orig)
print('DONE',flush=True)

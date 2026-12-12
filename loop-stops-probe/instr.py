mark='''{ if let Ok(path) = std::env::var("LS_MARK") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let a: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with('-')).collect(); let _ = writeln!(f, "%s\\t{}", a.join(" ")); } } }'''
def ed(p,a,b):
    s=open(p).read(); assert a in s,(p,a[:50]); s=s.replace(a,b,1); open(p,'w').write(s)
P='crates/geom/src/projection_policy.rs'
ed(P,'''        if length == 0.0 {
            return Some(at);''','''        if length == 0.0 {
            '''+(mark%'proj-zero')+'''
            return Some(at);''')
ed(P,'''        self.nearest.map(|(_, foot)| foot)''','''        '''+(mark%'proj-stall')+'''
        self.nearest.map(|(_, foot)| foot)''')
a='''            let moved = (j.du.map(mid) * (un - u) + j.dv.map(mid) * (vn - v)).norm();'''
ed('crates/geom/src/surfaces/projection.rs',a,a+'''
            if dist <= 1e-13 || moved <= 1e-13 '''+(mark%'proj-old-s'))
a='''                    if let Some(at) = progress.read(t, dist, ((tn - t) * speed).abs()) {'''
ed('crates/geom/src/curves/projection.rs',a,'''                    if dist <= 1e-13 || ((tn - t) * speed).abs() <= 1e-13 '''+(mark%'proj-old-c')+'\n'+a)
R='crates/geom-brep/src/ssi/refine.rs'
a='''        if stopped_falling(before, Some(at.refusal.residual)) {'''
ed(R,a,'''        if std::env::var("LS_DBG").is_ok() { eprintln!("ROUND samples={} limb={:?} margin={:?} residual={:?} stalled={}", states.len(), at.refusal.limb, at.refusal.margin, at.refusal.residual, stopped_falling(before, Some(at.refusal.residual))); }
        if stopped_falling(before, Some(at.refusal.residual)) { '''+(mark%'refine-stalled-any')+''' }
        if std::env::var("LS_NOSTALL").is_err() && stopped_falling(before, Some(at.refusal.residual)) {''')
ed(R,'''            return Err(SsiError::RefinementExhausted {
                stop: RefineStop::Stalled,''','''            '''+(mark%'refine-stall')+'''
            return Err(SsiError::RefinementExhausted {
                stop: RefineStop::Stalled,''')
open('crates/geom-brep/src/pair_section/spline_implicit/carry_rows.rs','a').write('''
#[cfg(test)]
#[path = "/home/user/ls-scratch/zz_ls_probe.rs"]
mod zz_ls_probe;
''')

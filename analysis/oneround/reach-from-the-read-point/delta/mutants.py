import subprocess, sys, os
os.chdir('/home/user/head')
env=dict(os.environ, CARGO_TARGET_DIR='/home/user/tgt-head')
TR='crates/topo/src/boolean/trace.rs'; O='crates/topo/src/offset_derive.rs'; B='crates/step-import/src/build.rs'
TOPO="test(a_trace_reads) | test(reach_delta_probes) | test(graze_reach) | test(offset_derive)"
SI="test(build::tests)"
RAYTO="let arm = |point| crate::cover::piece_reach_bounds(&carrier, params, ends, point).below();"
RAYW="            let arm = crate::cover::piece_reach_bounds(&carrier, params, ends, point).below();\n            crossing(surface, sense, t, point, dir, arm, band)"
ARC="crate::cover::piece_reach_bounds(&carrier, (T::zero(), run), ends, point)\n                        .below();"
READ="let arm = crate::cover::piece_reach_bounds(edge, span, ends, at).below();"
M={
 'M4a': (TR,RAYTO,"let arm = |_point: Point3<T>| geom_core::Lever::unsourced(run);"),
 'M4b': (TR,RAYTO,"let arm = |_point: Point3<T>| crate::cover::piece_reach_bounds(&carrier, params, ends, ends.0).below();"),
 'M4e': (TR,RAYW,"            let _ = &ends;\n            crossing(surface, sense, t, point, dir, geom_core::Lever::unsourced(reach), band)"),
 'M4h_raywhole_fromstart': (TR,RAYW,"            let arm = crate::cover::piece_reach_bounds(&carrier, params, ends, ends.0).below();\n            crossing(surface, sense, t, point, dir, arm, band)"),
 'M4c': (TR,ARC,"geom_brep::ExtentBall::of_covered(Some(&carrier.cover_over(geom::cover::ParamWindow::new(T::zero(), run)).unwrap())).lever();"),
 'M4f_arc_2r': (TR,ARC,"geom_core::Lever::unsourced(radius + radius);"),
 'M4i_arc_fromstart': (TR,ARC,"crate::cover::piece_reach_bounds(&carrier, (T::zero(), run), ends, ends.0).below();"),
 'M2c_above': (O,READ,"let arm = crate::cover::piece_reach_bounds(edge, span, ends, at).above();"),
 'M2a_extinf': (O,READ,"let arm = geom_brep::edge_extent_inf(edge, span.0, span.1);"),
 'M2g_seedpt': (O,"if !transversal(sine.abs(), p)? {","if !transversal(sine.abs(), carrier.eval(seed))? {"),
 'M2k_line_seedpt': (O,"let at = carrier.eval(if geom_core::is_finite_length(t) {","let at = carrier.eval(if false && geom_core::is_finite_length(t) {"),
 'M2m_poison_graze': (O,"            (Err(diag), false) => Err(diag),\n","            (Err(_), false) => Ok(false),\n"),
 'M6_printed_fallback': (B,"let edge = span_on(carrier, printed_edge).map_or(printed_edge, |span| (carrier, span));","let edge = printed_edge;"),
}
for n in sys.argv[1:] or list(M):
    f,old,new=M[n]; s=open(f).read(); assert s.count(old)==1,(n,s.count(old))
    open(f,'w').write(s.replace(old,new))
    try:
        pk,filt=(['-p','step-import'],SI) if f==B else (['-p','topo'],TOPO)
        r=subprocess.run(['cargo','nextest','run',*pk,'--no-fail-fast','-E',filt],env=env,capture_output=True,text=True,timeout=1800)
        out=r.stdout+r.stderr
        fails=sorted(set(l.split('] ')[-1].strip() for l in out.splitlines() if l.strip().startswith('FAIL [')))
        summ=[l.strip() for l in out.splitlines() if 'tests run' in l]
        if 'error[' in out: summ=['COMPILE ERROR: '+next(l for l in out.splitlines() if 'error[' in l)]
        print(n,summ,fails,flush=True)
    finally:
        open(f,'w').write(s)

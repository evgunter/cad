import subprocess, sys, os, time
R='/home/user/cad/'
S='/tmp/claude-0/-home-user-cad/d5e28755-8955-5e43-9245-34d28b599cd5/scratchpad/'
GB='crates/geom-brep/src/'
M = {
 'A1-diameter-in-mint': (GB+'extent.rs',
   '            bounds: edge_reach_bounds(carrier, span, vertex, above),',
   '            bounds: if cover_is_exact(carrier) { edge_reach_bounds(carrier, span, vertex, above) } else { LeverBounds::Exact(edge_extent_inf(carrier, span.0, span.1)) },'),
 'A2-below-alone': (GB+'extent.rs',
   '            let upper = decide_reported(names.0, margin(above), band)?;',
   '            let upper = lower;'),
 'A3-above-alone': (GB+'extent.rs',
   '            let lower = decide_reported(names.0, margin(below), band)?;\n            let upper = decide_reported(names.0, margin(above), band)?;',
   '            let upper = decide_reported(names.0, margin(above), band)?;\n            let lower = upper;'),
 'A4-greater-reach': (GB+'sector_shape.rs',
   '            bounds: a.min(b),',
   '            bounds: LeverBounds::Between { below: a.below().max(b.below()), above: a.above().max(b.above()) },'),
 'A5-straddle-as-zero-at-tip': (GB+'sector_shape.rs',
   '            } if diag.margin.rejected_sign() == Some(along)',
   '            } if diag.margin.rejected_sign() == Some(along) || diag.predicate.is_some_and(|p| p.ends_with("_straddle"))'),
 'A6-no-pivot-check': (GB+'sector_shape.rs',
   '            own.read_from_one_point(next),',
   '            own.read_from_one_point(next) || true,'),
 'R1-read-from-relabels-unwidened': (GB+'extent.rs',
   '        let moved = points_lever_from(at, [self.from]);',
   '        return Self { bounds: self.bounds, from: at };\n        #[allow(unreachable_code)]\n        let moved = points_lever_from(at, [self.from]);'),
 'R2-agreed-zero-served-at-below': (GB+'extent.rs',
   '                return Ok(if lower.sign == geom_core::Sign::Zero {\n                    upper\n',
   '                return Ok(if lower.sign == geom_core::Sign::Zero {\n                    lower\n'),
 'R3-divider-arm-is-bound-alone': (GB+'sector_shape.rs',
   '            bounds: b.min(divider.bounds),',
   '            bounds: b,'),
 'R4-apex-window-lever-x100': ('crates/topo/src/sector_shape.rs',
   '    let x = (angle * T::from_f64(0.5)).sin() * apex.half_angle.sin() * T::from_f64(2.0);',
   '    let x = (angle * T::from_f64(0.5)).sin() * apex.half_angle.sin() * T::from_f64(200.0);'),
 'R5-partner-tilt-lever-x100': ('crates/topo/src/sector_shape.rs',
   '        tilt.norm(),',
   '        tilt.norm() * T::from_f64(100.0),'),
 'R6-apex-tilt-lever-x100': ('crates/topo/src/sector_shape.rs',
   '            n_r.norm() * apex.half_angle.sin(),',
   '            n_r.norm() * apex.half_angle.sin() * T::from_f64(100.0),'),
 'R7-no-second-order-in-corner': ('crates/topo/src/star/corner.rs',
   '        let (Some(k), Some(kb)) = (d.bend, b.bend) else {',
   '        let (Some(k), Some(kb), true) = (d.bend, b.bend, false) else {'),
 'R8-divider-read-at-bound-alone': ('crates/topo/src/star/corner.rs',
   '        AimReach::Divider(corner) => CornerArm::beside_divider(bound, corner),',
   '        AimReach::Divider(_corner) => CornerArm::of(bound, bound),'),
 'R9-overlap-line-reach-from-second-bound': ('crates/topo/src/census.rs',
   '                    reach: crate::star::corner::AimReach::Edge(w.from.reach),',
   '                    reach: crate::star::corner::AimReach::Edge(w.to.reach),'),
}
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/tgt-r1')
log = open(S+'mutants.log','a')
for name in sys.argv[1:] or M:
    f, old, new = M[name]
    src = open(R+f).read()
    if src.count(old) != 1:
        print(name, 'PATTERN COUNT', src.count(old), file=log, flush=True); continue
    open(R+f,'w').write(src.replace(old, new))
    t=time.time()
    try:
        r = subprocess.run(['cargo','nextest','run','--profile','ci','-p','topo','-p','geom-brep','--no-fail-fast'], cwd=R, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        open(S+'mut-'+name+'.log','w').write(out)
        fails = sorted({l.split(')',1)[-1].strip() for l in out.splitlines() if l.strip().startswith(('FAIL [','SIGABRT','SIGSEGV'))})
        summ = [l for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
        print(name, int(time.time()-t), 's', summ[-1:] if summ else out[-800:], *fails, sep='\n  ', file=log, flush=True)
    finally:
        open(R+f,'w').write(src)
print('ALLDONE', file=log, flush=True)

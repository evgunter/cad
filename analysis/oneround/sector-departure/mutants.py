import subprocess, sys, os
R='/home/user/cad/'
M = {
 'M1-diameter-or-packed-norm': ('crates/topo/src/star/departure.rs',
   '''                let reach = crate::cover::edge_reach(body, edge, base).unwrap_or_else(|| {
                    unreachable!("{he:?}'s edge is certified, so its reach is read")
                });''',
   '''                let reach = EdgeReach::of_chord(base, base + tangent.get() * extent.length());'''),
 'M2a-below-alone': ('crates/geom-brep/src/extent.rs',
   '''            let lower = decide_reported(names.0, margin(below), band)?;
            let upper = decide_reported(names.0, margin(above), band)?;''',
   '''            let lower = decide_reported(names.0, margin(below), band)?;
            let upper = lower;'''),
 'M2b-above-alone': ('crates/geom-brep/src/extent.rs',
   '''            let lower = decide_reported(names.0, margin(below), band)?;
            let upper = decide_reported(names.0, margin(above), band)?;''',
   '''            let upper = decide_reported(names.0, margin(above), band)?;
            let lower = upper;'''),
 'M3-greater-reach': ('crates/geom-brep/src/sector_shape.rs',
   '''        Self(own.bounds().min(next.bounds()))''',
   '''        Self(LeverBounds::Between {
            below: own.bounds().below().max(next.bounds().below()),
            above: own.bounds().above().max(next.bounds().above()),
        })'''),
 'M4-straddle-as-zero-at-tip': ('crates/geom-brep/src/sector_shape.rs',
   '''            } if diag.margin.rejected_sign() == Some(along)''',
   '''            } if diag.margin.rejected_sign() == Some(along) || diag.predicate.is_some_and(|p| p.ends_with("_straddle"))'''),
}
FILTER = "test(sector_shape) | test(departure) | test(wedge) | test(corner) | test(fate) | test(lesser) | test(reach)"
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/sd-target', CARGO_INCREMENTAL='0', CARGO_BUILD_JOBS='3')
for name in sys.argv[1:] or M:
    f, old, new = M[name]
    src = open(R+f).read()
    assert old in src, name
    open(R+f,'w').write(src.replace(old, new))
    try:
        r = subprocess.run(['cargo','nextest','run','-p','topo','-p','geom-brep','--lib','--no-fail-fast','-E',FILTER], cwd=R, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        fails = sorted({l.split(')')[-1].strip() for l in out.splitlines() if l.strip().startswith('FAIL [')})
        summ = [l for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
        print(name, summ[-1:] if summ else out[-500:], *fails, sep='\n  ', flush=True)
    finally:
        open(R+f,'w').write(src)

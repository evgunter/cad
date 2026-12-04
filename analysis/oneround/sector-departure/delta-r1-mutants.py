import subprocess, sys, os, time
R='/home/user/head2/'
S='/tmp/claude-0/-home-user-cad/d5e28755-8955-5e43-9245-34d28b599cd5/scratchpad/d/'
GB='crates/geom-brep/src/'
M = {
 'D1-agreed-zero-at-below (r1 R2)': (GB+'extent.rs',
   '        return Ok(if lower.sign == geom_core::Sign::Zero {\n            upper\n',
   '        return Ok(if lower.sign == geom_core::Sign::Zero {\n            lower\n'),
 'D2-partner-tilt-x100 (r1 R5)': ('crates/topo/src/sector_shape.rs',
   '        tilt.norm(),', '        tilt.norm() * T::from_f64(100.0),'),
 'D3-overlap-line-at-second-bound (r1 R9)': ('crates/topo/src/census.rs',
   '            Cone::Corner(w) => w.from.reach().and_then(|reach| {',
   '            Cone::Corner(w) => w.to.reach().and_then(|reach| {'),
 'D4-gap-read-at-m-minus-g-only': (GB+'extent.rs',
   '                decide_reported(names.0, Margin::of(m + g), band)?,',
   '                decide_reported(names.0, Margin::of(m - g), band)?,'),
 'D5-gap-read-at-m-plus-g-only': (GB+'extent.rs',
   '                decide_reported(names.0, Margin::of(m - g), band)?,',
   '                decide_reported(names.0, Margin::of(m + g), band)?,'),
 'D6-wedge-side-drops-placed-gap': ('crates/topo/src/validate.rs',
   '            gap: reach.gap(),', '            gap: None,'),
 'D7-wedge-gaps-not-summed (max)': ('crates/topo/src/validate.rs',
   '        (Some(a), Some(b)) => Some(a + b),', '        (Some(a), Some(b)) => Some(a.max(b)),'),
 'D8-halves-swapped': ('crates/topo/src/cover.rs',
   '        piece_reach(carrier, (t, t1), (p, at_t1), p),\n        piece_reach(carrier, (t, t0), (p, at_t0), p),',
   '        piece_reach(carrier, (t, t0), (p, at_t0), p),\n        piece_reach(carrier, (t, t1), (p, at_t1), p),'),
 'D9-arm-gaps-not-summed (max)': (GB+'sector_shape.rs',
   '                (Some(g), Some(h)) => Some(g + h),', '                (Some(g), Some(h)) => Some(g.max(h)),'),
 'D10-placed-unwidened-above': (GB+'extent.rs',
   '                above: Lever::of_consumed_extent(above.length() + moved),',
   '                above: Lever::of_consumed_extent(above.length()),'),
 'D11-middle-harmonic-to-lesser': ('crates/topo/src/validate.rs',
   '                    Margin::levered(x * chord * b / (a + b), la)',
   '                    Margin::levered(x * chord * b / (a + b) * T::from_f64(2.0), la)'),
}
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/tgt-h2', CAD_FUZZ_SEED='7942')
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
        fails = sorted({l.split(')',1)[-1].strip() for l in out.splitlines() if l.strip().startswith(('FAIL [','SIGABRT','SIGSEGV'))})
        summ = [l for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
        print(name, int(time.time()-t), 's', summ[-1:] if summ else out[-800:], *fails, sep='\n  ', file=log, flush=True)
    finally:
        open(R+f,'w').write(src)
print('ALLDONE', file=log, flush=True)

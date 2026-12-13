#!/usr/bin/env python3
"""Mutants of PR 9147's head, one at a time: apply, run geom-brep's
curve_face rows (the PR's and the review probe's dump), hold the dump
against the exact oracle, restore."""
import subprocess, sys, os, re
R='/home/user/cad'
W=R+'/crates/geom-brep/src/curve_face/composite/walk.rs'
C=R+'/crates/geom-brep/src/certify.rs'
M={
 'm1_moved_one_band': (W, [("""    let (lo, hi) = sign_change(&side, (lo, hi), left);
    let t = geom_core::mid_param(lo, hi);""","""    let (lo, hi) = sign_change(&side, (lo, hi), left);
    let delta = T::from_f64(1e-9) / speed;
    let (lo, hi) = (lo + delta, hi + delta);
    let t = geom_core::mid_param(lo, hi);""")]),
 'm2_narrowed_one_band': (W, [("""    let (lo, hi) = sign_change(&side, (lo, hi), left);
    let t = geom_core::mid_param(lo, hi);""","""    let (lo, hi) = sign_change(&side, (lo, hi), left);
    let delta = T::from_f64(1e-9) / speed;
    let (lo, hi) = (lo + delta, hi);
    let t = geom_core::mid_param(lo, hi);""")]),
 'm3_hi_end_side_unproved': (W, [("""            Ok(s) if s == left.flip() => d = c,
            _ => c0 = c,""","""            Ok(s) if s == left.flip() => d = c,
            Err(_) => d = c,
            _ => c0 = c,""")]),
 'm3b_lo_end_side_unproved': (W, [("""            Ok(s) if s == left => a = c,
            _ => b = c,""","""            Ok(s) if s == left => a = c,
            Err(_) => a = c,
            _ => b = c,""")]),
 'm4_ends_not_moved_alone': (W, [("""    // Each end towards the middle no side was proved at.
    let (mut a, mut b) = (lo, gap);""","""    if true {
        return (lo, hi);
    }
    let (mut a, mut b) = (lo, gap);""")]),
 'm5_knot_smaller_speed': (W, [("first.max(second)","first.min(second)")]),
 'm6_bisections_20': (W, [("const BISECTIONS: u32 = 64;","const BISECTIONS: u32 = 20;")]),
 'm6b_bisections_40': (W, [("const BISECTIONS: u32 = 64;","const BISECTIONS: u32 = 40;")]),
 'm7_door_no_sign_read': (C, [("""                if closed.crosses() {
                    changes_sign("spline_composite_stored_root_bracket")?;
                }""","""                let _ = (closed, &changes_sign);""")]),
 'm8_door_no_inside': (C, [("""            (Door::SplineComposite, Held::Composite(closed)) => {
                inside()?;""","""            (Door::SplineComposite, Held::Composite(closed)) => {""")]),
 'm9_no_past_the_end_redirect': (W, [("""                Err(CompositeRefusal::Unsettled(Unsettled::Meter { row: BRACKET_SIDE })) => {
                    return past_the_end(piece, at_start, far, off, band);
                }""","""                Err(CompositeRefusal::Unsettled(Unsettled::Meter { row: BRACKET_SIDE })) if false => {
                    return past_the_end(piece, at_start, far, off, band);
                }""")]),
 'm10_speed_zero': (W, [("""            speed_hi: speed,
            crosses: true,""","""            speed_hi: speed * T::zero(),
            crosses: true,""")]),
 'm11_end_bracket_crosses_everything_false': (W, [("""            speed_hi: speed,
            crosses: true,""","""            speed_hi: speed,
            crosses: false,""")]),
 'm12_sign_change_on_first_halving_only': (W, [("""        let c = middle(lo, hi);
        match side(c) {
            Ok(Sign::Zero) => return (c, c),
            Ok(s) if s == left => lo = c,
            Ok(_) => hi = c,""","""        let c = middle(lo, hi);
        match side(c) {
            Ok(Sign::Zero) => return (c, c),
            Ok(s) if s == left => hi = c,
            Ok(_) => lo = c,""")]),
}
names = sys.argv[1:] or list(M)
env=dict(os.environ, CARGO_BUILD_JOBS='3', CARGO_TARGET_DIR='/home/user/review-target')
for n in names:
    f, reps = M[n]
    src=open(f).read(); s=src
    for a,b in reps:
        assert a in s, (n, a[:40])
        s=s.replace(a,b)
    open(f,'w').write(s)
    try:
        log=f'/home/user/mut/{n}.log'
        pk = ['-p','geom-brep'] + (['-p','topo'] if os.environ.get('TOPO') else [])
        flt = 'test(/curve_face::|store_rows|reach_rows|planar_lane_carrier_rows|face_reading_rows|end_rule_rows|curved_lane_spline_rows|offer_rows/)'
        r=subprocess.run(['cargo','nextest','run','--profile','ci',*pk,'--test-threads','3','--no-fail-fast','-E',flt,'--no-capture'],cwd=R,env=env,stdout=open(log,'w'),stderr=subprocess.STDOUT)
        out=open(log,errors='replace').read()
        fails=sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(?[^)]*\)?\s*(\S+ \S+)',out,re.M)))
        summ=re.findall(r'Summary.*',out)
        dump=[l for l in out.split('\n') if re.match(r'(FX|RUN|CROSS|DUALDIFF)\|',l)]
        open(f'/home/user/mut/{n}.dump','w').write('\n'.join(dump)+'\n')
        o=subprocess.run(['python3',R+'/review-probes/composite-r1/oracle.py',f'/home/user/mut/{n}.dump'],capture_output=True,text=True,timeout=600)
        open(f'/home/user/mut/{n}.oracle','w').write(o.stdout+o.stderr)
        iv=sum(1 for l in o.stdout.split('\n') if 'interval: lo=' in l and '<<<' in l)
        compiled = 'error: could not compile' not in out
        with open('/home/user/mut/SUMMARY.txt','a') as fh:
            fh.write(f"{n}: compiled={compiled} rc={r.returncode} {summ[-1] if summ else ''}\n  red rows ({len(fails)}): {fails[:12]}\n  oracle: interval brackets flagged={iv}; tail={o.stdout.strip().splitlines()[-1] if o.stdout.strip() else o.stderr[-200:]}\n")
    finally:
        open(f,'w').write(src)

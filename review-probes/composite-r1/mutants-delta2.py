#!/usr/bin/env python3
"""Second-delta mutants of PR 9147 at 900679ed."""
import subprocess, sys, os, re
R='/home/user/cad'
W=R+'/crates/geom-brep/src/curve_face/composite/walk.rs'
C=R+'/crates/geom-brep/src/certify.rs'
H=R+'/crates/geom-brep/src/half_angle.rs'
M={
 'p1_L_without_the_origin_term': (W, [("    let coordinate = |lo: T, hi: T, o: T| lo.abs().max(hi.abs()) + o.abs();","    let coordinate = |lo: T, hi: T, o: T| lo.abs().max(hi.abs()) + o.abs() * T::zero();")]),
 'p2_band_reach_zero': (W, [("    let bisected = Bisected::closed(&read, (lo, hi), speed);","    let bisected = Bisected::closed(&read, (lo, hi), if shallow { speed * T::zero() } else { speed });")]),
 'p3_door_proves_a_band_bracket': (C, [("                    Read::Proved => geom_core::k_stats::prove(row, margin),\n                    Read::Band | Read::Joined(_) => geom_core::k_stats::decide(row, margin, band),","                    Read::Proved | Read::Band => geom_core::k_stats::prove(row, margin),\n                    Read::Joined(_) => geom_core::k_stats::decide(row, margin, band),")]),
 'p4_knot_window_one_piece': (W, [("                    window.set((before.a, piece.b));","                    let _ = &window;")]),
 'p5_past_the_box_admitted': (W, [("                if !posed(far) {","                if false && !posed(far) {")]),
 'p6_L_as_the_larger_not_the_sum': (W, [("    let coordinate = |lo: T, hi: T, o: T| lo.abs().max(hi.abs()) + o.abs();","    let coordinate = |lo: T, hi: T, o: T| lo.abs().max(hi.abs()).max(o.abs());")]),
 'p7_joined_reach_zero': (W, [("    let bisected = Bisected::closed(&read, (lo, hi), speed);","    let bisected = Bisected::closed(&read, (lo, hi), if joined.is_some() && shallow { speed * T::zero() } else { speed });")]),
}
names = sys.argv[1:] or list(M)
env=dict(os.environ, CARGO_BUILD_JOBS='3', CARGO_TARGET_DIR='/home/user/review-target')
for n in names:
    f, reps = M[n]
    src=open(f).read(); s=src
    for a,b in reps:
        assert a in s, (n, a[:50])
        s=s.replace(a,b)
    open(f,'w').write(s)
    try:
        log=f'/home/user/mut/{n}.log'
        flt='test(/curve_face::|piece::|half_angle|store_rows|reach_rows|planar_lane_carrier_rows|face_reading|end_rule_rows|curved_lane_spline_rows/) - test(/r1_dump|r1_no_start/)'
        r=subprocess.run(['cargo','nextest','run','--profile','ci','-p','geom-brep','-p','topo','--test-threads','3','--no-fail-fast','-E',flt],cwd=R,env=env,stdout=open(log,'w'),stderr=subprocess.STDOUT)
        out=open(log,errors='replace').read()
        fails=sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(?[^)]*\)?\s*(\S+ \S+)',out,re.M)))
        summ=re.findall(r'Summary.*',out)
        with open('/home/user/mut/SUMMARY3.txt','a') as fh:
            fh.write(f"{n}: compiled={'could not compile' not in out} {summ[-1] if summ else ''}\n  red rows ({len(fails)}): {[x.split('::')[-1] for x in fails]}\n")
    finally:
        open(f,'w').write(src)

#!/usr/bin/env python3
"""Delta-review mutants of PR 9147 at head ad27299cd: apply one, run the
rows that could see it (geom-brep's curve_face, piece, half_angle and
store rows; with TOPO=1 the topo rows the PR moves), restore."""
import subprocess, sys, os, re
R='/home/user/cad'
W=R+'/crates/geom-brep/src/curve_face/composite/walk.rs'
C=R+'/crates/geom-brep/src/certify.rs'
P=R+'/crates/geom-brep/src/piece.rs'
M={
 'n1_door_no_sign_read': (C, [("""                    changes_sign(
                        "spline_composite_stored_root_bracket",
                        *closing == crate::curve_face::composite::Closing::Band,
                    )?;""","""                    let _ = (closing, &changes_sign);""")]),
 'n2_door_reads_outer_f64': (C, [("""            let (lo, hi) = found.held().ends();
            // A shallow""","""            let (lo, hi) = found.held().ends();
            let (lo, hi) = (T::from_f64(lo.lo()), T::from_f64(hi.hi()));
            // A shallow""")]),
 'n3_halvings_64': (P, [("pub(crate) const HALVINGS: u32 = 1100;","pub(crate) const HALVINGS: u32 = 64;")]),
 'n4_near_end_meter_arm_removed': (W, [("""                    Err(CompositeRefusal::Unsettled(Unsettled::Meter {
                        row: BRACKET_SIDE | BRACKET_BAND,
                    })) => {""","""                    Err(CompositeRefusal::Unsettled(Unsettled::Meter {
                        row: BRACKET_SIDE | BRACKET_BAND,
                    })) if false => {""")]),
 'n5_slope_pose_skipped': (W, [("            if !posed(slope_lever(&piece, &slope)) {","            if false && !posed(slope_lever(&piece, &slope)) {")]),
 'n6_never_shallow': (W, [("                Ok(!posed(far * root_lever(part, left, meters, &read)?))","                Ok(false && !posed(far * root_lever(part, left, meters, &read)?))")]),
 'n7_always_shallow': (W, [("                Ok(!posed(far * root_lever(part, left, meters, &read)?))","                Ok(true || !posed(far * root_lever(part, left, meters, &read)?))")]),
 'n8_pose_runs_at_interval': (W, [("    if !T::ROUNDED {\n        return true;\n    }","    if false && !T::ROUNDED {\n        return true;\n    }")]),
 'n9_band_end_stops_inside_the_band': (W, [("        Ok(None) | Err(_) if shallow => Side::Unproved,","        Ok(None) | Err(_) if shallow => Side::End,")]),
 'n10_door_proves_a_band_bracket': (C, [("""                        *closing == crate::curve_face::composite::Closing::Band,""","""                        false && *closing == crate::curve_face::composite::Closing::Band,""")]),
 'n11_reach_zero': (W, [("    let bisected = Bisected::closed(&read, (lo, hi), speed);","    let bisected = Bisected::closed(&read, (lo, hi), speed * T::zero());")]),
 'n12_L_without_the_surfaces_origin': (W, [("    far + (frame.origin() - origin).norm() + radii","    far + radii")]),
 'n13_posed_against_ten_boxes': (W, [("    let room = T::lit(geom_core::lit!(geom_core::tolerance::SESSION_BOX_EXTENT)) - lever;","    let room = T::lit(geom_core::lit!(10.0 * geom_core::tolerance::SESSION_BOX_EXTENT)) - lever;")]),
 'n14_posed_against_a_tenth_box': (W, [("    let room = T::lit(geom_core::lit!(geom_core::tolerance::SESSION_BOX_EXTENT)) - lever;","    let room = T::lit(geom_core::lit!(0.1 * geom_core::tolerance::SESSION_BOX_EXTENT)) - lever;")]),
 'n15_closing_recorded_proved': (W, [("    let closing = if shallow {\n        Closing::Band","    let closing = if false && shallow {\n        Closing::Band")]),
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
        pk = ['-p','geom-brep'] + (['-p','topo'] if os.environ.get('TOPO') else [])
        flt = 'test(/curve_face::|piece::|half_angle|store_rows|reach_rows|planar_lane_carrier_rows|face_reading_rows|end_rule_rows|curved_lane_spline_rows|offer_rows|arc_held/) - test(/r1_dump/)'
        r=subprocess.run(['cargo','nextest','run','--profile','ci',*pk,'--test-threads','3','--no-fail-fast','-E',flt],cwd=R,env=env,stdout=open(log,'w'),stderr=subprocess.STDOUT)
        out=open(log,errors='replace').read()
        fails=sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(?[^)]*\)?\s*(\S+ \S+)',out,re.M)))
        summ=re.findall(r'Summary.*',out)
        compiled = 'error: could not compile' not in out
        with open('/home/user/mut/SUMMARY2.txt','a') as fh:
            fh.write(f"{n}: compiled={compiled} {summ[-1] if summ else ''}\n  red rows ({len(fails)}): {[x.split('::')[-1] for x in fails]}\n")
    finally:
        open(f,'w').write(src)

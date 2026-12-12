#!/usr/bin/env python3
import subprocess, sys, os, re
W='/home/user/review-mut'; F=W+'/crates/geom-brep/src/props/curved.rs'
ORIG=subprocess.check_output(['git','-C',W,'show','HEAD:crates/geom-brep/src/props/curved.rs']).decode()
M = {
 'M1_zero_plus_one': [("Ok(Sign::Zero) => Ok((None, on_arc()?)),", "Ok(Sign::Zero) => Ok((Some(T::one()), on_arc()?)),")],
 'M2_height': [("""    let distance = (from_axis(arc.radius, (arc.centre - center).dot(arc.axis))
        - from_axis(arc.axis.cross(w).norm(), arc.axis.dot(w)))
        * radius;""", """    let _ = (from_axis(arc.radius, (arc.centre - center).dot(arc.axis))
        - from_axis(arc.axis.cross(w).norm(), arc.axis.dot(w)))
        * radius;
    let distance = arc.axis.dot(p - arc.centre);""")],
 'M3_band_escalates': [("""        Err(banded) => match on_arc() {
            Ok(false) => Ok((None, false)),
            _ => Err(banded),
        },""", """        Err(banded) => { let _ = on_arc(); Err(banded) }""")],
 'M4_old_span_sign': [("""    let f = (dt - T::pi()).select_le_zero(
        two * (dt * quarter).sin() - to_middle,
        to_gap - two * ((T::tau() - dt) * quarter).sin(),
    );""", """    let _ = (dt - T::pi()).select_le_zero(
        two * (dt * quarter).sin() - to_middle,
        to_gap - two * ((T::tau() - dt) * quarter).sin(),
    );
    let f = ps * cm + pc * sm - cm;""")],
 'M5_angles_swapped': [("""    let distance = (from_axis(arc.radius, (arc.centre - center).dot(arc.axis))
        - from_axis(arc.axis.cross(w).norm(), arc.axis.dot(w)))
        * radius;""", """    let distance = (from_axis(arc.axis.cross(w).norm(), arc.axis.dot(w))
        - from_axis(arc.radius, (arc.centre - center).dot(arc.axis)))
        * radius;""")],
 'M6a_branch_quarter2': [("geom::Azimuth::of(sine, cosine).about(geom::Quarter(1))", "geom::Azimuth::of(sine, cosine).about(geom::Quarter(2))")],
 'M6b_branch_quarter0': [("geom::Azimuth::of(sine, cosine).about(geom::Quarter(1))", "geom::Azimuth::of(sine, cosine).about(geom::Quarter(0))")],
 'M6c_branch_quarter3': [("geom::Azimuth::of(sine, cosine).about(geom::Quarter(1))", "geom::Azimuth::of(sine, cosine).about(geom::Quarter(3))")],
 'M7a_foot_unnormalized': [("""        span_membership(ps / foot, pc / foot, arc.extent.get()),""", """        span_membership(ps / (foot * T::zero() + arc.radius.powi(2)), pc / (foot * T::zero() + arc.radius.powi(2)), arc.extent.get()),""")],
 'M7b_foot_wrong_plane': [("""    let foot = (ps.powi(2) + pc.powi(2)).sqrt();""", """    let foot = (ps.powi(2) + pc.powi(2)).sqrt() * T::zero() + q.norm() * arc.radius;""")],
 'M8a_leads_accepts_zero': [("""                                Band::enclosure_sign()
                            ),
                            Ok(Sign::Positive)
                        ) {
                            return Ok(None);""", """                                Band::enclosure_sign()
                            ),
                            Ok(Sign::Positive | Sign::Zero)
                        ) {
                            return Ok(None);""")],
 'M8b_no_lead_check': [("""                                Band::enclosure_sign()
                            ),
                            Ok(Sign::Positive)
                        ) {
                            return Ok(None);""", """                                Band::enclosure_sign()
                            ),
                            Ok(Sign::Positive | Sign::Zero | Sign::Negative)
                        ) {
                            return Ok(None);""")],
 'M8c_leads_flipped': [("Margin::sign_of(lead),\n                                Band::enclosure_sign()", "Margin::sign_of(-lead),\n                                Band::enclosure_sign()")],
 'M9_plane_side_opposite': [("""        Ok(Sign::Positive) => Some(NonzeroSign::Positive),
        Ok(Sign::Negative) => Some(NonzeroSign::Negative),
        _ => None,""", """        Ok(Sign::Positive) => Some(NonzeroSign::Negative),
        Ok(Sign::Negative) => Some(NonzeroSign::Positive),
        _ => None,""")],
 'M10_circulation_flipped': [("left_holds_pole.flip().unit()", "left_holds_pole.unit()")],
 'M11_inband_reads_side': [("""            Ok(false) => Ok((None, false)),
            _ => Err(banded),""", """            Ok(false) => Ok((Some(T::one()), false)),
            _ => Err(banded),""")],
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target-mut')
FILT = "test(pole) | test(sphere) | test(meridian) | test(mesh1) | test(chart_singularity) | test(span)"
for n in names:
    s = ORIG
    for a, b in M[n]:
        assert s.count(a) == 1, (n, s.count(a))
        s = s.replace(a, b)
    open(F, 'w').write(s)
    res = []
    for eps, extra in (('1e-9', []), ('1e-12', ['-E', FILT]), ('1e-6', ['-E', FILT])):
        e = dict(env, CAD_TOLERANCE_EPS=eps)
        p = subprocess.run(['cargo','nextest','run','--profile','ci','-p','geom-brep','--no-fail-fast']+extra, cwd=W, env=e, capture_output=True, text=True)
        out = p.stdout + p.stderr
        if 'error[' in out or 'error:' in out and 'Summary' not in out:
            res.append((eps, 'BUILD-ERROR', re.findall(r'error.*', out)[:3])); break
        fails = sorted(set(re.findall(r'^\s+FAIL \[.*?\] \(.*?\) (\S+ \S+)', out, re.M)))
        summ = re.findall(r'Summary.*', out)
        res.append((eps, summ[-1] if summ else '?', fails))
    with open('/home/user/review-scratch/mut/results.txt', 'a') as f:
        f.write('== %s\n' % n)
        for eps, summ, fails in res:
            f.write('  eps %s: %s\n' % (eps, summ))
            for x in fails: f.write('     FAIL %s\n' % x)
open(F, 'w').write(ORIG)
open('/home/user/review-scratch/mut/done', 'w').write('done')

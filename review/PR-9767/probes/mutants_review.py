#!/usr/bin/env python3
"""Reviewer's mutant runner: the PR's own seven plus the reviewer's."""
import os, subprocess, sys, importlib.util, io, contextlib
ROOT = '/home/user/cad'
F = {'claim': 'crates/geom-brep/src/claim.rs', 'verdict': 'crates/topo/src/boolean/carrier_pair/verdict.rs',
     'contain': 'crates/topo/src/contain.rs', 'reach': 'crates/topo/src/face_reach.rs', 'extent': 'crates/geom-brep/src/extent.rs'}
OWN = {
    'datum_at_the_balls_centre': [('claim', "let site = reach.foot_on(second);", "let site = reach.ball().center();")],
    'one_faces_claims_only': [('verdict', "for (side, seat) in sides.iter_mut().zip(&held) {", "for (side, seat) in sides.iter_mut().zip(&held).take(1) {")],
    'one_faces_points_only': [('verdict', "    held.iter()\n        .flat_map(|seat| {", "    held.iter()\n        .take(1)\n        .flat_map(|seat| {")],
    'tilt_definite_sign_as_two': [('verdict', "    let diag = in_band.unwrap_or_else(|| {", "    if let Ok(ext) = super::pair_extent(a.body(), fa, b.body(), fb, band) && let Ok(geom_brep::carrier_eq::PairDoorReading::Verdict(geom_brep::CarrierVerdict::Differs { .. })) = geom_brep::carrier_eq::pair_door_reading(&ca, &cb, &ext.consumed(), band) { return Ok(Ok(PairVerdict::TwoKinds)); }\n    let diag = in_band.unwrap_or_else(|| {")],
    'abs_kept_on_the_witness': [('claim', "        Some((value, _)) => (value, true),", "        Some((value, _)) => (value.abs(), true),")],
    'tilt_ends_swapped': [('claim', "        (self.datum - half, self.datum + half)", "        (self.datum + half, self.datum - half)")],
    'two_at_a_point_of_neither_face': [('verdict', "                reach.known().iter().filter_map(move |&point| {", "                reach.known().iter().map(|&p| geom_brep::KnownPoint(p.point() + geom_core::Vec3::new(T::one(), T::one(), T::one()))).filter_map(move |point| {")],
}
MINE = {
    'R1_inside_skips_on_plane': [('contain', "            Ok(Sign::Zero)\n        ) {\n            return None;", "            Ok(_) | Err(_)\n        ) {\n            return None;")],
    'R2_inside_accepts_out': [('contain', "Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), margin, _)) => {", "Ok((CurvedPlacement::Trim(Some(FaceContainment::In | FaceContainment::Out)), margin, _)) => {")],
    'R3_unread_never_said': [('verdict', "known_inside |= !points.is_empty();", "known_inside |= true;")],
    'R3b_unread_always_said': [('verdict', "known_inside |= !points.is_empty();", "known_inside |= false;")],
    'R4_tilt_width_dropped': [('claim', "let half = self.width + self.rate * far;", "let half = self.rate * far;")],
    'R5_tilt_far_zero': [('claim', ".fold(T::zero(), |m, d| m.max(d));\n        let half", ".fold(T::zero(), |m, _| m);\n        let half")],
    'R6_cone_rate_without_half_angle': [('claim', "                    + (t1.get() - t2.get()).abs(),", "                    ,")],
    'R7_cylinder_datum_sign': [('claim', "            ) => Err((\n                r1.get() - r2.get(),", "            ) => Err((\n                r2.get() - r1.get(),")],
    'R8_step_four_chords': [('reach', "let step = chord.max(to_middle) * T::from_f64(0.25);", "let step = chord.max(to_middle) * T::from_f64(4.0);")],
    'R8b_no_window_middle': [('reach', "    out.extend(middle);\n", "    let _ = middle;\n")],
    'R9_inside_not_hulled': [('extent', "                    .chain(inside.iter().map(|p| p.point))\n", "                    .chain(inside.iter().take(0).map(|p| p.point))\n")],
    'R10_sphere_width_dropped': [('claim', "                width: (f1.origin() - f2.origin()).norm(),\n                rate: zero,", "                width: zero,\n                rate: zero,")],
    'R11_tilt_far_from_site_only': [('claim', "            .from\n            .iter()\n", "            .from\n            .iter()\n            .take(1)\n")],
}
M = {**OWN, **MINE}
TOPO = 'test(/carrier_pair|glued_pair|contact9|a_definite_sign|a_face_a_hundred|wedge_flush|refusal_routes|merge_faces|offer_rows|splitting::gate_reads|node_probe_rows|lever_rows|face_reach|contain::|tier3_tests|side_reader|tilted_sphere|a_ring_on/)'
def run(args):
    r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--no-fail-fast'] + args, cwd=ROOT, capture_output=True, text=True, timeout=3000)
    out = r.stdout + r.stderr
    fails = sorted({l.split()[-1] for l in out.splitlines() if l.strip().startswith('FAIL [')})
    return ('error[' in out or 'error: could not compile' in out), fails, out
for n in sys.argv[1:] or list(M):
    saved = {}
    try:
        for k, a, b in M[n]:
            path = os.path.join(ROOT, F[k])
            src = open(path).read()
            saved.setdefault(path, src)
            assert src.count(a) == 1, (n, a, src.count(a))
            open(path, 'w').write(src.replace(a, b))
        b1, f1, o1 = run(['-p', 'geom-brep', '--lib', '-E', 'test(/claim::rows/)'])
        b2, f2, o2 = run(['-p', 'topo', '-E', TOPO])
        open(f'/home/user/review-scratch/mut/{n}.out', 'w').write(o1 + o2)
        if b1 or b2:
            print(n, '| BROKEN', [l for l in (o1 + o2).splitlines() if l.startswith('error')][:3], flush=True)
        else:
            fails = f1 + f2
            print(n, '|', 'RED' if fails else 'SURVIVED', len(fails), fails, flush=True)
    except AssertionError as e:
        print(n, '| NOPLANT', e, flush=True)
    finally:
        for path, src in saved.items():
            open(path, 'w').write(src)
print('ALLDONE', flush=True)

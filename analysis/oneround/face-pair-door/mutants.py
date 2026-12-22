#!/usr/bin/env python3
"""Plants each mutant of the face-pair door (U1b) in turn, runs the rows
that read the door (topo) and the claim rows (geom-brep), records the
rows that go red, and restores the files. Tools, not product code.
Usage: mutants.py [name...]  (CARGO_TARGET_DIR must be set)"""
import os
import subprocess
import sys
ROOT = subprocess.run(['git', 'rev-parse', '--show-toplevel'], capture_output=True, text=True).stdout.strip()
F = {'claim': 'crates/geom-brep/src/claim.rs', 'verdict': 'crates/topo/src/boolean/carrier_pair/verdict.rs'}
M = {
    'datum_at_the_balls_centre': [('claim', "let site = reach.foot_on(second);", "let site = reach.ball().center();")],
    'one_faces_claims_only': [('verdict', "for (side, seat) in sides.iter_mut().zip(&held) {", "for (side, seat) in sides.iter_mut().zip(&held).take(1) {")],
    'one_faces_points_only': [('verdict', "    held.iter()\n        .flat_map(|seat| {", "    held.iter()\n        .take(1)\n        .flat_map(|seat| {")],
    'tilt_definite_sign_as_two': [
        ('verdict', "    let diag = in_band.unwrap_or_else(|| {", "    if let Ok(ext) = super::pair_extent(a.body(), fa, b.body(), fb, band) && let Ok(geom_brep::carrier_eq::PairDoorReading::Verdict(geom_brep::CarrierVerdict::Differs { .. })) = geom_brep::carrier_eq::pair_door_reading(&ca, &cb, &ext.consumed(), band) { return Ok(Ok(PairVerdict::TwoKinds)); }\n    let diag = in_band.unwrap_or_else(|| {"),
    ],
    'abs_kept_on_the_witness': [('claim', "        Some((value, _)) => (value, true),", "        Some((value, _)) => (value.abs(), true),")],
    'tilt_ends_swapped': [('claim', "        (self.datum - half, self.datum + half)", "        (self.datum + half, self.datum - half)")],
    'two_at_a_point_of_neither_face': [('verdict', "                reach.known().iter().filter_map(move |&point| {", "                reach.known().iter().map(|&p| geom_brep::KnownPoint(p.point() + geom_core::Vec3::new(T::one(), T::one(), T::one()))).filter_map(move |point| {")],
}
TOPO = 'test(/carrier_pair|glued_pair|contact9|a_definite_sign|a_face_a_hundred|wedge_flush|refusal_routes|merge_faces|offer_rows|splitting::gate_reads/)'
def run(args):
    r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--no-fail-fast', *args],
                       cwd=ROOT, capture_output=True, text=True, timeout=1800)
    out = r.stdout + r.stderr
    fails = sorted({line.split()[-1] for line in out.splitlines() if line.strip().startswith('FAIL [')})
    return ('error[' in out or 'error: could not compile' in out), fails, out
for n in sys.argv[1:] or list(M):
    saved = {}
    try:
        for k, a, b in M[n]:
            path = os.path.join(ROOT, F[k])
            if path not in saved:
                saved[path] = open(path).read()
            src = open(path).read()
            assert src.count(a) == 1, (n, a, src.count(a))
            open(path, 'w').write(src.replace(a, b))
        b1, f1, o1 = run(['-p', 'geom-brep', '--lib', '-E', 'test(/claim::rows/)'])
        b2, f2, o2 = run(['-p', 'topo', '-E', TOPO])
        if b1 or b2:
            err = [line for line in (o1 + o2).splitlines() if line.startswith('error')][:3]
            print(n, '| BROKEN', err, flush=True)
        else:
            fails = f1 + f2
            print(n, '|', 'RED' if fails else 'SURVIVED', len(fails), fails, flush=True)
    finally:
        for path, src in saved.items():
            open(path, 'w').write(src)

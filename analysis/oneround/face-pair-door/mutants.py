#!/usr/bin/env python3
"""Plants each mutant of the face-pair door (U1b) in turn, runs the rows
that read the door (topo) and the claim rows (geom-brep), records the
rows that go red, and restores the files. Tools, not product code.
Usage: mutants.py [name...]  (CARGO_TARGET_DIR must be set)"""
import os
import subprocess
import sys
ROOT = subprocess.run(['git', 'rev-parse', '--show-toplevel'], capture_output=True, text=True).stdout.strip()
F = {
    'claim': 'crates/geom-brep/src/claim.rs',
    'verdict': 'crates/topo/src/boolean/carrier_pair/verdict.rs',
    'face_reach': 'crates/topo/src/face_reach.rs',
    'extent': 'crates/geom-brep/src/extent.rs',
}
M = {
    'datum_at_the_balls_centre': [('claim', "let site = reach.foot_on(second);", "let site = reach.ball().center();")],
    'one_faces_claims_only': [('verdict', "sides.iter_mut().zip(held).enumerate() {", "sides.iter_mut().zip(held).enumerate().take(1) {")],
    'one_faces_points_only': [('verdict', "    held.iter()\n        .flat_map(|seat| {\n            seat.faces.iter().flat_map(move |(_, reach)| {", "    held.iter()\n        .take(1)\n        .flat_map(|seat| {\n            seat.faces.iter().flat_map(move |(_, reach)| {")],
    # The tilt rung's definite sign restored as two carriers, answered as
    # `TwoKinds`: the one verdict that holds no point.
    'tilt_definite_sign_as_two_kinds': [
        ('verdict', "    let (diag, quoted) = match in_band {", "    if let Ok(ext) = super::pair_extent(a.body(), fa, b.body(), fb, band) && let Ok(geom_brep::carrier_eq::PairDoorReading::Verdict(geom_brep::CarrierVerdict::Differs { .. })) = geom_brep::carrier_eq::pair_door_reading(&ca, &cb, &ext.consumed(), band) { return Ok(Ok(PairVerdict::TwoKinds)); }\n    let (diag, quoted) = match in_band {"),
    ],
    'abs_kept_on_the_witness': [('claim', "        Some((value, _)) => (value, true),", "        Some((value, _)) => (value.abs(), true),")],
    'tilt_ends_swapped': [('claim', "        (self.datum - half, self.datum + half)", "        (self.datum + half, self.datum - half)")],
    # The Some door reads a point off the one listed (A2 keeps a known
    # point from being minted outside its face, so the shift is planted
    # where the door reads the point).
    'two_at_a_point_of_neither_face': [('claim', "    let p = point.point();\n    let signed = Cover::points(vec![p])", "    let p = point.point() + geom_core::Vec3::new(T::one(), T::one(), T::one());\n    let signed = Cover::points(vec![p])")],
    # The point inside a face (PR 9596's design).
    'mint_any_placement': [
        ('face_reach', "(CurvedPlacement::Trim(Some(FaceContainment::In)), PlacementPass::Plane(margin)) => {", "(CurvedPlacement::Trim(Some(_)), PlacementPass::Plane(margin)) => {"),
        ('face_reach', "(CurvedPlacement::Trim(Some(FaceContainment::In)), PlacementPass::CurvedInterior) => {", "(CurvedPlacement::Trim(Some(_)), PlacementPass::CurvedInterior) => {"),
    ],
    'inside_never_asked': [('face_reach', "    let points = inside_points(body, face, band);", "    let points: Vec<geom_brep::InsidePoint<T>> = Vec::new();")],
    'unread_swapped': [('verdict', "CoincidenceMeasure::Undecided(diag) if !quoted_known => CoincidenceMeasure::Unread(diag),", "CoincidenceMeasure::Undecided(diag) if quoted_known => CoincidenceMeasure::Unread(diag),")],
    'with_inside_no_hull': [('extent', "        Region::holding(region.cover.clone(), known)\n            .map(Self::Region)", "        Ok::<_, NotAPoint<T>>(Region { cover: region.cover.clone(), known })\n            .map(Self::Region)")],
    'candidate_off_carrier': [('face_reach', "            out.extend(surface.foot(m + across * side));", "            out.push(m + across * side);")],
    # C3: each kind's tilt without the datum it is widened or moved by.
    # (The far distance read from the site alone is no mutant: it is the
    # bound, proved at `Tilt`'s doc.)
    'sphere_tilt_without_the_centres_separation': [('claim', "                datum: r1.get() - r2.get(),\n                width: (f1.origin() - f2.origin()).norm(),", "                datum: r1.get() - r2.get(),\n                width: zero,")],
    'cone_tilt_without_the_half_angles_difference': [('claim', "\n                    + (t1.get() - t2.get()).abs(),", ",")],
    'torus_tilt_without_its_width': [('claim', "width: crate::TorusDisplacement::of(data(f1, r1), data(f2, r2)).upper,", "width: zero,")],
    # A1: a point that stands off its face's cover is taken as known.
    'inside_off_cover_taken': [('extent', "                Ok(geom_core::Sign::Positive) => {", "                Ok(geom_core::Sign::Positive) if false => {")],
    # A1: a gap in band refuses (the withdrawn rule).
    # A8: every two-carrier pair read on a face's own reading.
    'census_every_two_unparted': [('verdict', "        if parted {\n            continue;", "        if false {\n            continue;")],
    # The per-face rule of "unread" turned back into any face of either seat.
    'unread_any_face': [('verdict', "    let quoted_known = known_inside[quoted.0]\n        .get(quoted.1)\n        .copied()\n        .unwrap_or(false);", "    let _ = quoted;\n    let quoted_known = known_inside.iter().flatten().any(|&k| k);")],
    'inside_in_band_refused': [('extent', "                Err(diag) if diag.margin.is_invalid() => {", "                Err(diag) => {")],
}
TOPO = 'test(/carrier_pair|glued_pair|contact9|a_definite_sign|a_face_a_hundred|wedge_flush|refusal_routes|merge_faces|offer_rows|splitting::gate_reads|node_probe|face_pair_door_classes|tier3|review_m2_pr3|side_reader_aims|a_ring_on_a_sphere|opposed_box_review_rows|in_band_readers/)'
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
        b1, f1, o1 = run(['-p', 'geom-brep', '--lib', '-E', 'test(/claim::rows|extent::tests/)'])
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

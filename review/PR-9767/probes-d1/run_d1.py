#!/usr/bin/env python3
"""Delta-1 mutants of the reviewer's own: each planted, the door's rows run, the file restored."""
import os, subprocess, sys
ROOT = '/home/user/cad'
F = {'verdict': 'crates/topo/src/boolean/carrier_pair/verdict.rs', 'extent': 'crates/geom-brep/src/extent.rs', 'census': 'crates/topo/src/census.rs'}
M = {
    'D3_knife_edge_panics_again': [('verdict', "        None => first_in_band(&held, band).unwrap_or_else(|| {", "        None => first_in_band(&held, band).filter(|_| false).unwrap_or_else(|| {")],
    'D4_unread_by_any_face': [('verdict', "    let quoted_known = known_inside[quoted.0]\n        .get(quoted.1)\n        .copied()\n        .unwrap_or(false);", "    let quoted_known = { let _ = quoted; known_inside.iter().flatten().any(|k| *k) };")],
    'D5_parted_reads_boundary_only': [('verdict', "        if parted(seat_held, &inside.region) {\n            continue;\n        }", "        if false && parted(seat_held, &inside.region) {\n            continue;\n        }")],
    'D6_not_a_number_gap_hulls': [('extent', "                Err(diag) if diag.margin.is_invalid() => {", "                Err(diag) if false && diag.margin.is_invalid() => {")],
    'D7_census_unparted_stays_the_sweeps': [('census', "            }) => UndecidedReading::Unparted { relation, reading },", "            }) => { let _ = (relation, reading); continue }")],
}
TOPO = 'test(/carrier_pair|glued_pair|contact|a_definite_sign|a_face_a_hundred|wedge_flush|refusal_routes|merge_faces|offer_rows|splitting::gate_reads|node_probe_rows|lever_rows|face_reach|contain::|tier3_tests|side_reader|tilted_sphere|a_ring_on|face_pair_door_classes|census|opposed_box|in_band_readers|review_m2/)'
def run(args):
    r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--no-fail-fast'] + args, cwd=ROOT, env=dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target'), capture_output=True, text=True, timeout=3000)
    out = r.stdout + r.stderr
    fails = sorted({l.split()[-1] for l in out.splitlines() if l.strip().startswith('FAIL [')})
    return ('error[' in out or 'error: could not compile' in out), fails, out
if sys.argv[1:] == ['--check']:
    for n, ms in M.items():
        for k, a, b in ms:
            print(n, open(os.path.join(ROOT, F[k])).read().count(a))
    sys.exit(0)
for n in sys.argv[1:] or list(M):
    saved = {}
    try:
        for k, a, b in M[n]:
            path = os.path.join(ROOT, F[k]); src = open(path).read(); saved.setdefault(path, src)
            assert src.count(a) == 1, (n, a, src.count(a))
            open(path, 'w').write(src.replace(a, b))
        b1, f1, o1 = run(['-p', 'geom-brep', '--lib', '-E', 'test(/claim::rows|extent::/)'])
        b2, f2, o2 = run(['-p', 'topo', '-E', TOPO])
        open(f'/home/user/review-scratch/mut/d1-{n}.out', 'w').write(o1 + o2)
        if b1 or b2:
            print(n, '| BROKEN', [l for l in (o1 + o2).splitlines() if l.startswith('error')][:3], flush=True)
        else:
            print(n, '|', 'RED' if f1 + f2 else 'SURVIVED', len(f1 + f2), f1 + f2, flush=True)
    except AssertionError as e:
        print(n, '| NOPLANT', e, flush=True)
    finally:
        for path, src in saved.items():
            open(path, 'w').write(src)
print('ALLDONE', flush=True)
